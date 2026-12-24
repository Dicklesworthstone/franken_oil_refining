//! What a catalytic cracker leaves in its products, set on one plant and held against the feeds of three laboratories (RC-33.58).
//!
//! The rule stands on the bead since before the feeds were opened, and the forecast since before the answers were read. Two of its four forecasts hold: where
//! a raw gas oil's sulfur goes, and how much hydrogen the liquids keep. Two fail: how much more a hydrotreated feed converts, and how rich in sulfur each
//! single liquid is. What failed is not in the library. It is calculated here to say by how much.
//!
//! `scripts/plant/cracker_products_reference.py` is the second calculation. Lines that begin with `number` (case, quantity, FORL, measured, second calculation,
//! allowed difference to it) or `verdict` go into the log of `scripts/e2e/rc_33_cracker_products.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::coker::{Elements, GasPart};
use forl_flowsheet::cracker::{COKE_HYDROGEN, GASES, NITROGEN_IN_COKE, SULFUR, Yields, divide};
use forl_flowsheet::network::published::ModelError;
use plant::{figures, plant};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/cracker_products_reference.tsv");
const RUNS: &str = include_str!("../../../tests/fixtures/plant/cracker_runs.tsv");
const TOWER: &str = include_str!("../../../tests/fixtures/plant/crude_vacuum_reference.tsv");
const PLANT: &str = "cracker/pashikanti";
const GULF: &str = "cracker/us-3997430-raw";
const RAW: &str = "cracker/us-7591939-raw";
/// Of US 7,591,939, the raw one first.
const FEEDS: [&str; 6] = [
    "raw",
    "hydrotreated-1",
    "hydrotreated-2",
    "hydrotreated-3",
    "tar-sands",
    "hydrocracker-bottoms",
];
/// The feeds of NIPER-658 whose whole liquid was analysed: a gas oil, a whole residue and its neutral part.
const LIQUIDS: [usize; 3] = [1, 4, 6];
const GRAMS: Elements = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];
/// What the bead's rule allows: wt% of conversion, in 100 of the sulfur, in 100 of the printed value, and wt% of hydrogen.
const CONVERSION_ALLOWED: f64 = 3.0;
const SULFUR_ALLOWED: f64 = 8.0;
const CONTENT_ALLOWED: f64 = 30.0;
const HYDROGEN_ALLOWED: f64 = 0.4;
/// What the two calculations may differ by.
const APART: f64 = 0.01;

type Numbers = BTreeMap<(String, String), f64>;

fn bed(number: usize, quantity: &str) -> f64 {
    plant(&format!("cracker/niper-658-{number}"), quantity)
}

fn patent(feed: &str, quantity: &str) -> f64 {
    plant(&format!("cracker/us-7591939-{feed}"), quantity)
}

fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let all: Vec<f64> = values.into_iter().collect();
    assert!(!all.is_empty());
    all.iter().sum::<f64>() / all.len() as f64
}

fn rms(ours: &[f64], theirs: &[f64]) -> f64 {
    assert_eq!(ours.len(), theirs.len());
    mean(ours.iter().zip(theirs).map(|(a, b)| (a - b).powi(2))).sqrt()
}

/// In 100 of what the plant's feed brings of an element.
fn part(stream: &str, element: &str) -> f64 {
    let of = |stream: &str| {
        plant(PLANT, &format!("{stream}_flow")) * plant(PLANT, &format!("{stream}_{element}"))
    };
    100.0 * of(stream) / of("feed")
}

/// Every gas in the plant's sheet with its carbon and hydrogen atoms, and what else is in there with its grams per mole.
const ATOMS: [(&str, u16, u16); 13] = [
    ("h2", 0, 2),
    ("c1", 1, 4),
    ("c2", 2, 6),
    ("c2=", 2, 4),
    ("c3", 3, 8),
    ("c3=", 3, 6),
    ("nc4", 4, 10),
    ("ic4", 4, 10),
    ("ic4=", 4, 8),
    ("c2-c4=", 4, 8),
    ("t2-c4=", 4, 8),
    ("c2-c5=", 5, 10),
    ("t2-c5=", 5, 10),
];
const OTHERS: [(&str, f64); 4] = [
    ("n2", 28.014),
    ("co", 28.010),
    ("co2", 44.009),
    ("h2s", 34.076),
];

fn weight(carbon: u16, hydrogen: u16) -> f64 {
    f64::from(carbon) * GRAMS[0] + f64::from(hydrogen) * GRAMS[1]
}

/// kmol/h of everything in one of the plant's gas streams, by the sheet's names.
fn moles(stream: &str) -> BTreeMap<String, f64> {
    let start = format!("{stream}_");
    let shares: Vec<(String, f64)> = figures()
        .into_iter()
        .filter(|f| f.case == PLANT && f.unit == "mol%")
        .filter_map(|f| Some((f.quantity.strip_prefix(&start)?.to_owned(), f.value())))
        .collect();
    let grams = |name: &str| {
        let gas = ATOMS.iter().find(|a| a.0 == name).map(|a| weight(a.1, a.2));
        let other = || OTHERS.iter().find(|o| o.0 == name).map(|o| o.1);
        gas.or_else(other).unwrap_or_else(|| panic!("{name}"))
    };
    let together: f64 = shares.iter().map(|(name, share)| share * grams(name)).sum();
    let flow = plant(PLANT, &format!("{stream}_flow"));
    let each = |(name, share)| (name, flow * share / together);
    shares.into_iter().map(each).collect()
}

/// Mol% of a gas in the plant's dry gas and LPG together, without what came over from the regenerator and without hydrogen sulfide.
fn in_gas(carbon: u16, hydrogen: u16) -> f64 {
    let both = [moles("dry_gas"), moles("lpg")];
    let of = |wanted: &dyn Fn(u16, u16) -> bool| -> f64 {
        let names = ATOMS.iter().filter(|a| wanted(a.1, a.2));
        names
            .flat_map(|a| both.iter().filter_map(move |stream| stream.get(a.0)))
            .sum()
    };
    100.0 * of(&|c, h| (c, h) == (carbon, hydrogen)) / of(&|_, _| true)
}

/// Stratiev and others 2024, equation 3: wt% converted at the most gasoline. It speaks for the hydrogen that its source names, and for nothing else.
/// It failed (`the_conversion_law_misses_hydrotreated_feeds`), so the library does not have it.
fn converted(hydrogen: f64) -> Option<f64> {
    let law = |quantity| plant("cracker/crackability", quantity);
    let within = (law("hydrogen_low")..=law("hydrogen_high")).contains(&hydrogen);
    within.then(|| law("most") / (1.0 + law("factor") * (-law("steepness") * hydrogen).exp()))
}

/// Wt% of hydrogen by the density at 15 °C, from the same equation.
fn by_density(gravity: f64) -> f64 {
    let law = |quantity| plant("cracker/crackability", quantity);
    law("hydrogen_at_no_density") - law("hydrogen_per_density") * gravity
}

/// Wt% of hydrogen in the liquids that a feed of the laboratory would leave.
fn left(number: usize) -> f64 {
    let of = |quantity| bed(number, quantity);
    let [hydrogen, sulfur] = ["feed_hydrogen", "feed_sulfur"].map(of);
    let feed = [
        100.0 - hydrogen - sulfur,
        hydrogen,
        sulfur,
        0.0,
        0.0,
        0.0,
        0.0,
    ];
    let yields = Yields {
        gas: of("gas"),
        liquids: of("gasoline") + of("light_cycle_oil") + of("heavy_cycle_oil"),
        coke: of("coke"),
    };
    let liquids = divide(feed, &yields, GRAMS)
        .expect("the feed can be cracked")
        .liquids;
    100.0 * liquids[1] / liquids.iter().sum::<f64>()
}

/// kg/h of Leona's two vacuum gas oils together, and their wt% of hydrogen and sulfur.
fn leona() -> (f64, [f64; 2]) {
    let rows: Vec<Vec<&str>> = TOWER
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    let of = |place: &str, wanted: &dyn Fn(&[&str]) -> bool| -> f64 {
        let there = rows.iter().filter(|row| row[0] == place && wanted(row));
        there.map(|row| row[3].parse::<f64>().unwrap()).sum()
    };
    let oils = ["light_gas_oil", "heavy_gas_oil"];
    let kg = oils.map(|oil| of(oil, &|row| row[2] == "kg/h"));
    let whole = kg[0] + kg[1];
    let holds = |element: &str| {
        let [light, heavy] = oils.map(|oil| of(oil, &|row| row[1] == element));
        (kg[0] * light + kg[1] * heavy) / whole
    };
    (whole, [holds("hydrogen"), holds("sulfur")])
}

fn ours() -> [f64; 4] {
    [
        SULFUR.hydrogen_sulfide,
        SULFUR.gasoline,
        SULFUR.cycle_oils,
        SULFUR.coke,
    ]
}

fn gulf(case: &str) -> [f64; 4] {
    ["hydrogen_sulfide", "gasoline", "cycle_oil", "flue_gas"]
        .map(|name| plant(case, &format!("sulfur_in_{name}")))
}

/// Gasoline and cycle oils taken together, as the laboratory did.
fn three([gas, gasoline, oils, coke]: [f64; 4]) -> [f64; 3] {
    [gas, gasoline + oils, coke]
}

fn content(stream: &str) -> f64 {
    100.0 * plant(PLANT, &format!("{stream}_sulfur")) / plant(PLANT, "feed_sulfur")
}

/// Every number, under the names of the second calculation's table.
static NUMBERS: LazyLock<Numbers> = LazyLock::new(|| {
    let mut found = Numbers::new();
    let mut put = |case: &str, quantity: &str, value: f64| {
        let old = found.insert((case.into(), quantity.into()), value);
        assert!(old.is_none(), "{case} {quantity}");
    };
    let fourteen = |quantity| mean((1..=14).map(|n| bed(n, quantity)));
    let [coke, liquid] = ["sulfur_in_coke", "sulfur_in_liquid"].map(fourteen);
    let average = [100.0 - coke - liquid, liquid, coke];
    put("bed", "sulfur_in_coke", coke);
    put("bed", "sulfur_in_liquid", liquid);
    put("bed", "sulfur_in_hydrogen_sulfide", average[0]);
    put("bed", "nitrogen_in_liquid", fourteen("nitrogen_in_liquid"));

    let sour = moles("sour_gas")["h2s"] * GRAMS[2];
    let sour = 100.0 * sour / (plant(PLANT, "feed_flow") * plant(PLANT, "feed_sulfur") / 100.0);
    let liquids = ["naphtha", "light_cycle_oil", "bottoms"];
    let sulfur: f64 = liquids.iter().map(|s| part(s, "sulfur")).sum();
    put("plant", "sulfur_in_hydrogen_sulfide", sour);
    put("plant", "sulfur_found", sour + sulfur);

    // What the library holds.
    put("law", "sulfur_in_hydrogen_sulfide", SULFUR.hydrogen_sulfide);
    put("law", "sulfur_in_gasoline", SULFUR.gasoline);
    put("law", "sulfur_in_cycle_oil", SULFUR.cycle_oils);
    put("law", "sulfur_in_coke", SULFUR.coke);
    put("law", "nitrogen_in_coke", NITROGEN_IN_COKE);
    put("law", "coke_hydrogen", COKE_HYDROGEN);
    let [mut kg, mut bound] = [0.0; 2];
    for GasPart {
        carbon,
        hydrogen,
        percent,
    } in GASES
    {
        put("gas", &format!("c{carbon}h{hydrogen}"), percent);
        kg += percent * weight(carbon, hydrogen);
        bound += percent * weight(0, hydrogen);
    }
    put("gas", "hydrogen", 100.0 * bound / kg);

    // What failed.
    let contents = [content("light_cycle_oil"), content("bottoms")];
    put("law", "light_cycle_oil_sulfur", contents[0]);
    put("law", "heavy_cycle_oil_sulfur", contents[1]);
    let law = FEEDS.map(|feed| converted(by_density(patent(feed, "feed_density"))).unwrap());
    let ace = FEEDS.map(|feed| patent(feed, "conversion"));
    for (feed, value) in FEEDS.iter().zip(law) {
        put(&format!("us-7591939-{feed}"), "conversion", value);
    }

    let foretold = LIQUIDS.map(left);
    for (number, value) in LIQUIDS.iter().zip(foretold) {
        put(&format!("niper-658-{number}"), "liquid_hydrogen", value);
    }
    let there = LIQUIDS.map(|n| bed(n, "liquid_hydrogen"));
    let brought = LIQUIDS.map(|n| bed(n, "feed_hydrogen"));

    let from_raw = |six: [f64; 6]| [1, 2, 3, 4, 5].map(|i| six[i] - six[0]);
    put("miss", "conversion", rms(&from_raw(law), &from_raw(ace)));
    put("miss", "conversion_rival", rms(&[0.0; 5], &from_raw(ace)));
    put("miss", "conversion_absolute", rms(&law, &ace));
    let seen = gulf(GULF);
    put("miss", "sulfur", rms(&ours(), &seen));
    put("miss", "sulfur_without_coke", rms(&ours()[..3], &seen[..3]));
    put("miss", "sulfur_of_three", rms(&three(ours()), &three(seen)));
    put("miss", "sulfur_of_three_rival", rms(&average, &three(seen)));
    for (name, value) in [
        ("light_cycle_oil_sulfur", contents[0]),
        ("heavy_cycle_oil_sulfur", contents[1]),
        ("sulfur_in_gasoline", SULFUR.gasoline),
    ] {
        put("miss", name, 100.0 * (value / plant(RAW, name) - 1.0));
    }
    put("miss", "hydrogen", rms(&foretold, &there));
    put("miss", "hydrogen_rival", rms(&brought, &there));

    let (whole, [hydrogen, held]) = leona();
    let brought = whole * held / 1e5;
    put("leona", "conversion", converted(hydrogen).unwrap());
    put("leona", "sulfur", brought);
    put(
        "leona",
        "sulfur_as_hydrogen_sulfide",
        brought * SULFUR.hydrogen_sulfide / 100.0,
    );
    put("leona", "sulfur_burnt", brought * SULFUR.coke / 100.0);
    found
});

fn number(case: &str, quantity: &str) -> f64 {
    NUMBERS[&(case.to_owned(), quantity.to_owned())]
}

/// What was measured beside a number of the table.
fn measured(case: &str, quantity: &str) -> Option<f64> {
    let there = match (case, quantity) {
        ("law", "sulfur_in_coke") => (GULF.to_owned(), "sulfur_in_flue_gas"),
        ("law", "light_cycle_oil_sulfur" | "heavy_cycle_oil_sulfur") => (RAW.to_owned(), quantity),
        ("law", name) if name.starts_with("sulfur_in") => (GULF.to_owned(), quantity),
        (_, "conversion" | "liquid_hydrogen") if case != "leona" && case != "miss" => {
            (format!("cracker/{case}"), quantity)
        }
        _ => return None,
    };
    Some(plant(&there.0, there.1))
}

fn verdict(name: &str, holds: bool, text: &str) {
    let word = if holds { "holds" } else { "fails" };
    println!("verdict {name} {word}: {text}");
}

fn hundredths(value: f64) -> f64 {
    (100.0 * value).round() / 100.0
}

#[test]
fn a_second_calculation_finds_the_same() {
    let mut most: f64 = 0.0;
    let mut told = 0;
    for line in SECOND.lines().skip(1) {
        let row: Vec<&str> = line.split('\t').collect();
        let (own, second) = (number(row[0], row[1]), row[2].parse::<f64>().unwrap());
        let seen = measured(row[0], row[1]).map_or("-".to_owned(), |m| m.to_string());
        println!(
            "number {} {} {own:.5} {seen} {second:.5} {APART}",
            row[0], row[1]
        );
        most = most.max((own - second).abs());
        told += 1;
    }
    assert_eq!(told, NUMBERS.len());
    let text = format!("{told} numbers, at most {most:.5} apart; allowed {APART}");
    verdict("second_calculation", most < APART, &text);
    assert!(most < APART, "{most}");
}

#[test]
fn the_conversion_law_misses_hydrotreated_feeds() {
    let [miss, rival, whole] = ["conversion", "conversion_rival", "conversion_absolute"]
        .map(|name| hundredths(number("miss", name)));
    verdict(
        "conversion",
        miss < CONVERSION_ALLOWED && miss < rival,
        &format!(
            "five hydrotreated feeds against the raw one, off by {miss} wt%, allowed {CONVERSION_ALLOWED}; no difference at all {rival}; the six as they are {whole}"
        ),
    );
    assert_eq!([miss, rival, whole], [7.59, 7.78, 8.59]);
    // Every feed converts better than the law says.
    for feed in FEEDS {
        assert!(patent(feed, "conversion") > number(&format!("us-7591939-{feed}"), "conversion"));
    }
    for outside in [9.4, 14.3] {
        assert_eq!(converted(outside), None);
    }
}

#[test]
fn the_plants_shares_know_where_gulfs_sulfur_goes() {
    let of = |name| hundredths(number("miss", name));
    let [miss, without, three, rival] = [
        "sulfur",
        "sulfur_without_coke",
        "sulfur_of_three",
        "sulfur_of_three_rival",
    ]
    .map(of);
    verdict(
        "sulfur",
        miss < SULFUR_ALLOWED && three < rival,
        &format!(
            "off by {miss} in 100 over four shares, allowed {SULFUR_ALLOWED}; {without} without the coke's, which was no longer blind; {three} over three, the laboratory's average {rival}"
        ),
    );
    assert_eq!([miss, without, three, rival], [2.55, 2.77, 3.21, 15.23]);

    // The same oil after hydrotreating: what is left cracks worst, and the shares do not know it.
    let desulfurized = gulf("cracker/us-3997430-desulfurized");
    let off = rms(&ours(), &desulfurized);
    println!(
        "also Gulf's oil desulfurized leaves {desulfurized:?}, the shares are off by {off:.1}"
    );
    assert!(off > SULFUR_ALLOWED);
}

#[test]
fn no_single_liquid_holds_what_the_plants_sheet_says() {
    let of = |name| hundredths(number("miss", name));
    let misses = [
        "light_cycle_oil_sulfur",
        "heavy_cycle_oil_sulfur",
        "sulfur_in_gasoline",
    ]
    .map(of);
    let [light, heavy, gasoline] = misses;
    verdict(
        "single_liquids",
        misses.iter().all(|m| m.abs() < CONTENT_ALLOWED),
        &format!(
            "Petro-Canada's light cycle oil {light}%, heavy cycle oil {heavy}%, gasoline {gasoline}%, allowed {CONTENT_ALLOWED}% each"
        ),
    );
    assert_eq!(misses, [-46.90, 79.49, -52.45]);
    for feed in FEEDS {
        let of = |quantity| patent(feed, quantity);
        println!(
            "also {feed}: {} ppm of sulfur, {} in 100 of it in gasoline, light cycle oil {} and heavy {} in 100 of the feed's content",
            of("feed_sulfur"),
            of("sulfur_in_gasoline"),
            of("light_cycle_oil_sulfur"),
            of("heavy_cycle_oil_sulfur"),
        );
    }
}

#[test]
fn gas_and_coke_leave_the_liquids_their_hydrogen() {
    let [miss, rival] = ["hydrogen", "hydrogen_rival"].map(|name| hundredths(number("miss", name)));
    verdict(
        "hydrogen",
        miss < HYDROGEN_ALLOWED && miss < rival,
        &format!(
            "three liquids off by {miss} wt%, allowed {HYDROGEN_ALLOWED}; the feed's own hydrogen {rival}"
        ),
    );
    assert_eq!([miss, rival], [0.33, 0.51]);
}

/// The sheet's products hold a fifth more sulfur than its feed, so the rule takes the coke's share from the laboratory and gives hydrogen sulfide the rest.
#[test]
fn the_plants_sheet_does_not_close() {
    let found = number("plant", "sulfur_found");
    assert_eq!(hundredths(found), 119.78);
    let range = |quantity: &'static str| {
        let all = (1..=14).map(move |n| bed(n, quantity));
        [
            all.clone().fold(f64::INFINITY, f64::min),
            all.fold(0.0, f64::max),
        ]
    };
    let [coke, nitrogen] = ["sulfur_in_coke", "nitrogen_in_liquid"].map(range);
    println!(
        "also the coke of fourteen feeds holds {coke:?} in 100 of their sulfur, their liquids {nitrogen:?} in 100 of their nitrogen, the plant's {:.2}",
        100.0 - NITROGEN_IN_COKE
    );
    assert_eq!([coke, nitrogen], [[1.0, 8.9], [10.6, 30.3]]);

    // The library's numbers against the sheet.
    for (name, own) in [
        ("naphtha", SULFUR.gasoline),
        ("light_cycle_oil", SULFUR.cycle_oils),
    ] {
        let more = if name == "naphtha" {
            0.0
        } else {
            part("bottoms", "sulfur")
        };
        assert!((own - part(name, "sulfur") - more).abs() < 5.1e-4, "{name}");
    }
    let liquids = ["naphtha", "light_cycle_oil", "bottoms"].map(|s| part(s, "nitrogen"));
    assert!((100.0 - NITROGEN_IN_COKE - liquids.iter().sum::<f64>()).abs() < 5.1e-3);
    for gas in GASES {
        let sheet = in_gas(gas.carbon, gas.hydrogen);
        assert!(
            (gas.percent - sheet).abs() < 5.1e-3,
            "C{}H{}: {sheet}",
            gas.carbon,
            gas.hydrogen
        );
    }
    assert!((ours().iter().sum::<f64>() - 100.0).abs() < 1e-9);
    assert!((GASES.iter().map(|gas| gas.percent).sum::<f64>() - 100.0).abs() < 1e-9);
    let head: Vec<&str> = RUNS.lines().next().unwrap().split('\t').collect();
    let column = head
        .iter()
        .position(|name| *name == "coke_hydrogen")
        .unwrap();
    let mut runs: Vec<f64> = RUNS
        .lines()
        .skip(1)
        .map(|line| line.split('\t').nth(column).unwrap().parse().unwrap())
        .collect();
    runs.sort_by(f64::total_cmp);
    assert_eq!((runs.len(), runs[17]), (35, COKE_HYDROGEN));
}

/// 100 kg of a raw gas oil with metals, and yields that do not sum to 100.
const OIL: Elements = [85.9, 12.1, 1.6, 0.399, 0.0, 0.000_4, 0.000_6];
const MADE: Yields = Yields {
    gas: 24.2,
    liquids: 70.4,
    coke: 5.0,
};

#[test]
fn every_element_is_somewhere() {
    let made = divide(OIL, &MADE, GRAMS).unwrap();
    let mut gas = [0.0; 7];
    for (part, kmol) in GASES.iter().zip(made.gases) {
        gas[0] += f64::from(part.carbon) * GRAMS[0] * kmol;
        gas[1] += f64::from(part.hydrogen) * GRAMS[1] * kmol;
    }
    gas[1] += 2.0 * GRAMS[1] * made.hydrogen_sulfide;
    gas[2] += GRAMS[2] * made.hydrogen_sulfide;
    for i in 0..7 {
        let out = gas[i] + made.liquids[i] + made.coke[i];
        assert!((out - OIL[i]).abs() < 1e-12, "{i}: {out}");
    }
    let whole = MADE.gas + MADE.liquids + MADE.coke;
    for (held, made) in [
        (gas, MADE.gas),
        (made.liquids, MADE.liquids),
        (made.coke, MADE.coke),
    ] {
        assert!((held.iter().sum::<f64>() - 100.0 * made / whole).abs() < 1e-9);
    }
    // The metals stay on the catalyst.
    assert_eq!(made.coke[5..], OIL[5..]);
    let tenfold = divide(OIL.map(|kg| 10.0 * kg), &MADE, GRAMS).unwrap();
    assert!((tenfold.liquids[1] - 10.0 * made.liquids[1]).abs() < 1e-9);
}

#[test]
fn what_cannot_be_cracked_is_refused() {
    let with = |i: usize, kg: f64| {
        let mut oil = OIL;
        oil[i] = kg;
        oil
    };
    let small = Yields { coke: 1e-3, ..MADE };
    let gassy = Yields {
        gas: 90.0,
        liquids: 5.0,
        coke: 5.0,
    };
    let none = Yields {
        gas: 0.0,
        liquids: 0.0,
        coke: 0.0,
    };
    let cases = [
        ("oxygen", with(4, 0.1), MADE),
        ("less than nothing", with(1, -1.0), MADE),
        ("not a number", with(0, f64::NAN), MADE),
        ("coke that cannot hold its nitrogen", OIL, small),
        ("gas with more hydrogen than the feed", OIL, gassy),
        ("no yields", OIL, none),
        ("a yield below nothing", OIL, Yields { gas: -1.0, ..MADE }),
    ];
    for (name, oil, yields) in cases {
        let refusal = divide(oil, &yields, GRAMS).expect_err(name);
        assert!(
            matches!(refusal, ModelError::OutsideRange { .. }),
            "{name}: {refusal:?}"
        );
        assert_eq!(refusal.refusal_code(), Some(106), "{name}");
    }
}

/// Only told: Leona's gas oils hold almost three times the sulfur of the plant's feed.
#[test]
fn what_leonas_gas_oils_would_give() {
    let of = |name| number("leona", name);
    println!(
        "also Leona's {:.1} t/h of vacuum gas oil bring {:.2} t/h of sulfur: {:.2} would leave as hydrogen sulfide and {:.2} be burnt off the catalyst",
        leona().0 / 1000.0,
        of("sulfur"),
        of("sulfur_as_hydrogen_sulfide"),
        of("sulfur_burnt"),
    );
    assert!(of("sulfur_as_hydrogen_sulfide") > 10.0 * of("sulfur_burnt"));
}
