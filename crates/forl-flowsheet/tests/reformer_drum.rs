//! The drum and the recontactor behind the reformer that Pashikanti followed (2011), held against the plant's analyses of the gas (RC-33.45).
//!
//! What leaves the plant goes round with its own recycle gas until the drum gives back what it was assumed to receive. The rest of the drum's gas is
//! compressed, cooled and parted, and its gas meets the drum's liquid at a higher pressure, as page 332 draws it. The answers were known before, so this is
//! no forecast. Nothing is fitted.
//!
//! `scripts/plant/reformer_drum_reference.py` does the same sums without FORL. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_reformer_drum.sh`.

#[path = "light_column/mod.rs"]
mod light_column;
#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;
#[path = "reformer_products/mod.rs"]
mod reformer_products;

use forl_flowsheet::drum::{Drum, Loop, Parted, Stream};
use forl_flowsheet::light_column::ColumnError;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, PHASES_PA, Side};
use light_column::{ZERO_C, printed};
use reformer_products::{GASES, PRODUCTS};
use std::collections::HashMap;
use std::sync::LazyLock;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/reformer_drum.tsv");
/// The file has six decimals. The two calculations do not differ by more.
const SAME: f64 = 2e-6;
/// The plant's analyses stop at pentane.
const JUDGED: [&str; 8] = [
    "hydrogen",
    "methane",
    "ethane",
    "propane",
    "isobutane",
    "n-butane",
    "isopentane",
    "n-pentane",
];
/// What the rule allows: moles in the wrong place among 100, the root mean square of ln(calculated/measured) of propane to pentane, and the weight.
const ALLOWED: [f64; 3] = [1.0, 0.20, 0.05];

struct Section {
    read: HashMap<&'static str, f64>,
    oils: Hydrocarbons,
    names: &'static [&'static str],
    net_mol_s: Vec<f64>,
    hydrogen_mol_s: f64,
    drums: [Drum; 3],
}

struct Gases {
    round: Loop,
    first: Parted,
    second: Parted,
}

/// Shares of a printed gas.
fn analysis(read: &HashMap<&str, f64>, names: &[&str], stream: &str) -> Vec<f64> {
    let mut shares = vec![0.0; names.len()];
    for (key, name) in GASES {
        let at = names.iter().position(|n| *n == name).unwrap();
        shares[at] += read.get(format!("{stream}_{key}").as_str()).unwrap_or(&0.0);
    }
    let all: f64 = shares.iter().sum();
    shares.iter().map(|x| x / all).collect()
}

/// Moles a second of the reactors' feed, whose analysis is in percent by weight.
fn naphtha(read: &HashMap<&str, f64>) -> f64 {
    let number = |key: String| read.get(key.as_str()).copied().unwrap_or(0.0);
    let kg_mol = |carbon: u32, more: f64| {
        f64::from(carbon) * 12.011e-3 + (2.0 * f64::from(carbon) + more) * 1.008e-3
    };
    let mut mol_kg = 0.0;
    for (kind, more) in [("p", 2.0), ("n", 0.0), ("a", -6.0)] {
        for carbon in 5..=10 {
            mol_kg += number(format!("feed_{kind}{carbon}")) / 100.0 / kg_mol(carbon, more);
        }
    }
    for i in 1..=4 {
        mol_kg += number(format!("feed_a8_{i}")) / 100.0 / kg_mol(8, -6.0);
    }
    read["feed_rate"] / 3.6 * mol_kg
}

/// Everything that the calculation takes from the printed table.
fn section(read: HashMap<&'static str, f64>) -> Section {
    let names = PRODUCTS.names.as_slice();
    let oils = Hydrocarbons::new(names).unwrap();
    let rich = analysis(&read, names, "rich_gas");
    let mol_s = read["rich_gas_rate"] / 3.6 / weight(&oils, &rich);
    let mut net_mol_s: Vec<f64> = rich.iter().map(|y| y * mol_s).collect();
    for stream in &PRODUCTS.streams {
        net_mol_s = sum(&net_mol_s, stream);
    }
    let drum = |step: &str| Drum {
        kelvin: read[format!("{step}_temperature").as_str()] + ZERO_C,
        pascal: 1e3 * read[format!("{step}_pressure").as_str()],
    };
    Section {
        drums: ["separator", "first_recontactor", "second_recontactor"].map(drum),
        hydrogen_mol_s: read["hydrogen_to_oil"] * naphtha(&read),
        read,
        oils,
        names,
        net_mol_s,
    }
}

static SECTION: LazyLock<Section> = LazyLock::new(|| section(printed("reformer/pashikanti")));

static GASES_FOUND: LazyLock<Gases> = LazyLock::new(|| SECTION.run());

fn weight(oils: &Hydrocarbons, mol_s: &[f64]) -> f64 {
    oils.kg_mol().iter().zip(mol_s).map(|(m, n)| m * n).sum()
}

fn sum(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(a, b)| a + b).collect()
}

impl Section {
    fn run(&self) -> Gases {
        let [drum, first, second] = &self.drums;
        let hydrogen = self.names.iter().position(|n| *n == "hydrogen").unwrap();
        let round = drum.with_recycle(&self.oils, &self.net_mol_s, hydrogen, self.hydrogen_mol_s);
        let round = round.unwrap();
        let first = first.part(&self.oils, &[&round.gas]).unwrap();
        let second = second.part(&self.oils, &[&first.gas, &round.liquid]);
        Gases {
            second: second.unwrap(),
            round,
            first,
        }
    }

    /// The shares that the plant's analyses print.
    fn judged(&self, mol_s: &[f64]) -> [f64; 8] {
        let of = |name| mol_s[self.names.iter().position(|n| *n == name).unwrap()];
        let shares = JUDGED.map(of);
        let all: f64 = shares.iter().sum();
        shares.map(|n| n / all)
    }

    /// Moles in the wrong place among 100, and the root mean square of ln(calculated/measured) of propane to pentane.
    fn score(&self, mol_s: &[f64], stream: &str) -> [f64; 2] {
        let here = self.judged(mol_s);
        let there = self.judged(&analysis(&self.read, self.names, stream));
        let apart: f64 = here.iter().zip(there).map(|(a, b)| (a - b).abs()).sum();
        let heavy = here.iter().zip(there).skip(3);
        let squares: f64 = heavy.map(|(a, b)| (a / b).ln().powi(2)).sum();
        [50.0 * apart, (squares / 5.0).sqrt()]
    }

    /// The separator that stands in the example refinery: everything up to butane is gas, everything else liquid.
    fn perfect(&self) -> Vec<f64> {
        let each = self.net_mol_s.iter().zip(self.oils.kg_mol());
        each.map(|(n, m)| if *m < 0.06 { *n } else { 0.0 })
            .collect()
    }
}

impl Gases {
    fn quantities(&self) -> Vec<(String, f64)> {
        let mut out = Vec::new();
        let to_column = sum(&self.first.liquid.mol_s, &self.second.liquid.mol_s);
        for (stream, mol_s) in [
            ("recycle_gas", &self.round.recycle_mol_s),
            ("rich_gas", &self.second.gas.mol_s),
            ("drum_liquid", &self.round.liquid.mol_s),
            ("to_the_column", &to_column),
        ] {
            let all: f64 = mol_s.iter().sum();
            let shares = SECTION.names.iter().zip(mol_s);
            out.extend(shares.map(|(name, n)| (format!("{stream}_{name}"), 100.0 * n / all)));
            out.push((format!("{stream}_rate"), 3.6 * weight(&SECTION.oils, mol_s)));
        }
        for (step, parted) in [("first", &self.first), ("second", &self.second)] {
            let megawatt = parted.heat_and_work_w / 1e6;
            out.push((format!("{step}_step_heat_and_work"), megawatt));
        }
        out
    }
}

#[test]
fn forl_and_python_agree() {
    let found: HashMap<String, f64> = GASES_FOUND.quantities().into_iter().collect();
    let rows = SECOND.lines().skip(1);
    let mut apart: f64 = 0.0;
    let mut compared = 0;
    for row in rows {
        let [quantity, there, _] = row.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{row}");
        };
        let (forl, second) = (found[quantity], there.parse::<f64>().unwrap());
        println!("number {quantity} {second:.6} {forl:.6}");
        assert!((forl - second).abs() < SAME, "{quantity}: {forl}, {second}");
        apart = apart.max((forl - second).abs());
        compared += 1;
    }
    assert_eq!(compared, found.len());
    println!("verdict most_apart {apart:.1e}");
}

/// The rule of the bead: three counts for the hydrogen-rich gas, two for the recycle gas, and both rivals. The pentanes break three of the five.
#[test]
fn the_pentanes_break_the_rule() {
    let rich = &GASES_FOUND.second.gas.mol_s;
    let perfect = SECTION.perfect();
    let mut held = Vec::new();
    for (stream, printed, mol_s, stated) in [
        (
            "recycle_gas",
            "recycle",
            &GASES_FOUND.round.recycle_mol_s,
            [1.191, 0.531],
        ),
        ("rich_gas", "rich_gas", rich, [0.158, 0.405]),
    ] {
        let own = SECTION.score(mol_s, printed);
        println!("verdict {stream}_mol_in_100 {:.4}", own[0]);
        println!("verdict {stream}_heavy_rms {:.4}", own[1]);
        for (score, there) in own.iter().zip(stated) {
            assert!((score - there).abs() < 1e-3, "{stream}: {own:?}");
        }
        held.extend(
            own.iter()
                .zip(ALLOWED)
                .map(|(score, limit)| *score <= limit),
        );
        let mut rivals = vec![("perfect", &perfect)];
        if stream == "rich_gas" {
            rivals.push(("no_recontactor", &GASES_FOUND.round.gas.mol_s));
        }
        for (rival, mol_s) in rivals {
            let there = SECTION.score(mol_s, printed);
            println!("verdict {stream}_{rival}_mol_in_100 {:.4}", there[0]);
            assert!(own[0] < there[0] && own[1] < there[1], "{stream}, {rival}");
        }
    }
    let ratio = 3.6 * weight(&SECTION.oils, rich) / SECTION.read["rich_gas_rate"];
    println!("verdict rich_gas_weight_ratio {ratio:.4}");
    held.push((ratio - 1.0).abs() <= ALLOWED[2]);
    assert_eq!(held, [false, false, true, false, true]);
}

/// Found when the answers were known, and no part of the verdict. The analyses have no line beyond pentane and add up to 100. If they call everything
/// from pentane on pentane, both gases hold every count of the rule. The thesis does not say what its analyzer does.
#[test]
fn what_is_heavier_than_pentane_fills_the_gap() {
    for (stream, printed, mol_s) in [
        ("recycle_gas", "recycle", &GASES_FOUND.round.recycle_mol_s),
        ("rich_gas", "rich_gas", &GASES_FOUND.second.gas.mol_s),
    ] {
        let lumped = |mol_s: &[f64]| {
            let all: f64 = mol_s.iter().sum();
            let of = |name| mol_s[SECTION.names.iter().position(|n| *n == name).unwrap()] / all;
            let mut shares: Vec<f64> = JUDGED[..6].iter().map(|name| of(*name)).collect();
            shares.push(1.0 - shares.iter().sum::<f64>());
            shares
        };
        let here = lumped(mol_s);
        let there = lumped(&analysis(&SECTION.read, SECTION.names, printed));
        let (last, print) = (100.0 * here[6], 100.0 * there[6]);
        println!("verdict {stream}_pentane_and_heavier_mol_percent {last:.4}");
        assert!((last / print - 1.0).abs() < 0.04, "{last} and {print}");
        let apart: f64 = here.iter().zip(&there).map(|(a, b)| (a - b).abs()).sum();
        let squares = here.iter().zip(&there).skip(3);
        let squares: f64 = squares.map(|(a, b)| (a / b).ln().powi(2)).sum();
        let score = [50.0 * apart, (squares / 4.0).sqrt()];
        println!("verdict {stream}_lumped_mol_in_100 {:.4}", score[0]);
        println!("verdict {stream}_lumped_heavy_rms {:.4}", score[1]);
        assert!(score[0] < 0.5 && score[1] < 0.1, "{stream}: {score:?}");
        let sums = GASES.map(|(key, _)| {
            let key = format!("{printed}_{key}");
            SECTION.read.get(key.as_str()).copied().unwrap_or(0.0)
        });
        assert!((sums.iter().sum::<f64>() - 100.0).abs() < 0.005);
    }
}

#[test]
fn nothing_is_lost() {
    let Gases {
        round,
        first,
        second,
    } = &*GASES_FOUND;
    let near = |a: &[f64], b: &[f64], within: f64| {
        let all: f64 = a.iter().sum();
        for (a, b) in a.iter().zip(b) {
            assert!((a - b).abs() < within * all, "{a} and {b}");
        }
    };
    // What the plant makes leaves the drum, and all of it leaves the recontactor.
    near(
        &SECTION.net_mol_s,
        &sum(&round.gas.mol_s, &round.liquid.mol_s),
        1e-11,
    );
    near(
        &round.gas.mol_s,
        &sum(&first.gas.mol_s, &first.liquid.mol_s),
        1e-13,
    );
    let last = sum(&second.gas.mol_s, &second.liquid.mol_s);
    near(&SECTION.net_mol_s, &sum(&last, &first.liquid.mol_s), 1e-11);
    let heat = |parted: &Parted, streams: &[&Stream]| {
        let before: f64 = streams.iter().map(|s| s.w).sum();
        let after = parted.gas.w + parted.liquid.w;
        assert!((after - before - parted.heat_and_work_w).abs() < 1e-3);
    };
    heat(first, &[&round.gas]);
    heat(second, &[&first.gas, &round.liquid]);
    // The loop has settled: the drum gives back the gas that it was assumed to receive.
    let feed = sum(&SECTION.net_mol_s, &round.recycle_mol_s);
    let once = Stream {
        mol_s: feed,
        w: 0.0,
    };
    let again = SECTION.drums[0].part(&SECTION.oils, &[&once]).unwrap();
    near(
        &again.gas.mol_s,
        &sum(&round.gas.mol_s, &round.recycle_mol_s),
        1e-11,
    );
}

/// Neither substance of a pair gains by changing from the gas to the liquid.
#[test]
fn gas_and_liquid_are_in_balance() {
    let Gases {
        round,
        first,
        second,
    } = &*GASES_FOUND;
    let parted = [
        (&round.gas, &round.liquid),
        (&first.gas, &first.liquid),
        (&second.gas, &second.liquid),
    ];
    for (drum, (gas, liquid)) in SECTION.drums.iter().zip(parted) {
        let phase = |stream: &Stream, side| {
            let all: f64 = stream.mol_s.iter().sum();
            let shares: Vec<f64> = stream.mol_s.iter().map(|n| n / all).collect();
            let phase = SECTION.oils.phase(drum.kelvin, drum.pascal, &shares, side);
            let each = phase.unwrap().ln_fugacity.into_iter().zip(shares);
            each.map(|(ln, x)| ln + x.ln()).collect::<Vec<_>>()
        };
        let (above, below) = (phase(gas, Side::Vapor), phase(liquid, Side::Liquid));
        for ((above, below), name) in above.iter().zip(below).zip(SECTION.names) {
            assert!((above - below).abs() < 1e-9, "{name}: {above} and {below}");
        }
    }
}

/// The plant's analysis of the recycle gas is what the loop is held against. It goes into nothing.
#[test]
fn the_printed_recycle_gas_is_not_used() {
    let changed = |prefix: &str, factor: f64| {
        let mut read = printed("reformer/pashikanti");
        let mut touched = 0;
        for (key, value) in read.iter_mut() {
            if key.starts_with(prefix) {
                *value *= factor;
                touched += 1;
            }
        }
        (touched, section(read).run().quantities())
    };
    let found = GASES_FOUND.quantities();
    // Each analysis on its own scale, and one substance more than the others.
    for (prefix, touched) in [("recycle_", 9), ("recycle_ic5", 1)] {
        assert_eq!(changed(prefix, 0.5), (touched, found.clone()));
    }
    // What does go in moves everything.
    let (touched, more) = changed("hydrogen_to_oil", 1.5);
    assert_eq!(touched, 1);
    assert_ne!(more, found);
}

#[test]
fn one_phase_and_what_cannot_be() {
    let oils = Hydrocarbons::new(&["hydrogen", "propane", "toluene"]).unwrap();
    let stream = |mol_s: [f64; 3]| Stream {
        mol_s: mol_s.to_vec(),
        w: 0.0,
    };
    let drum = Drum {
        kelvin: 304.0,
        pascal: 8e5,
    };
    let gas = drum.part(&oils, &[&stream([5.0, 0.1, 0.0])]).unwrap();
    assert!(gas.liquid.mol_s.iter().all(|n| *n == 0.0) && gas.liquid.w == 0.0);
    let liquid = drum.part(&oils, &[&stream([0.0, 0.1, 5.0])]).unwrap();
    assert!(liquid.gas.mol_s.iter().all(|n| *n == 0.0) && liquid.gas.w == 0.0);
    let code = |error: ColumnError| error.refusal_code();
    let refused = |streams: &[&Stream]| code(drum.part(&oils, streams).unwrap_err());
    assert_eq!(refused(&[]), Some(110));
    assert_eq!(refused(&[&stream([1.0, -0.1, 1.0])]), Some(110));
    let short = Stream {
        mol_s: vec![1.0],
        w: 0.0,
    };
    assert_eq!(refused(&[&short]), Some(110));
    let high = Drum {
        pascal: PHASES_PA[1] + 1.0,
        ..drum
    };
    let above = high.part(&oils, &[&stream([1.0, 1.0, 1.0])]).unwrap_err();
    assert_eq!(code(above), Some(106));
    let round = |net: [f64; 3], carrier, mol_s| {
        let found = drum.with_recycle(&oils, &net, carrier, mol_s);
        found.map(|l| l.turns).map_err(code)
    };
    assert!(round([5.0, 0.5, 2.0], 0, 20.0).unwrap() > 1);
    assert_eq!(round([0.0, 0.5, 2.0], 0, 20.0), Err(Some(110)));
    assert_eq!(round([5.0, 0.5, 2.0], 3, 20.0), Err(Some(110)));
    assert_eq!(round([5.0, 0.5, 2.0], 0, 0.0), Err(Some(110)));
}
