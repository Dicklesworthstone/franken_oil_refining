//! FORL's gas plant against a second real one: ENAP's refinery at Bío Bío in Chile, as designed and on a day of operation (RC-33.69).
//!
//! The judge is a thesis: Fariña Peña, Universidad de Concepción, 2025. It prints what the plant's designer foresaw and what its instruments and its laboratory
//! said on 2 February 2025. The rule was stamped at 06:50:52 UTC on 2026-12-25, when the text had been read with every digit covered. Settings and feeds were opened
//! after that, the forecast was stamped at 07:04:28 UTC, and only then were the results opened. The stamped forecast holds on the design and on the day's
//! temperatures. It fails on the day's fuel gas.
//!
//! The thesis reserves all rights. `bio_bio_flows.tsv` therefore has no table of it, but what FORL calculated from its tables: the fresh feeds added up, the two
//! washes as flows, and sums of the recycles. Of the day's settings the thesis prints the feeds, both ratios of liquid to gas and the temperature behind the reboiler.
//! The drum, the pressures and the temperatures of both washes, both side coolers and the stripper's feed are the design's.
//!
//! `scripts/plant/bio_bio_reference.py` is the second calculation. Lines that begin with `number` or `verdict` go into the log of `scripts/e2e/rc_33_bio_bio.sh`.

#[path = "../../forl-unitops/tests/plant/mod.rs"]
mod plant;

use forl_flowsheet::gas_plant::reabsorb;
use forl_flowsheet::mixing::Mixing;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Side, Split};
use forl_flowsheet::staged::{Column, ColumnError, Feed, Limit, Settled, Start};
use forl_thermo_bridge::petroleum::{self, Cut};
use std::collections::HashMap;
use std::sync::LazyLock;

const ZERO_C: f64 = 273.15;
const KG_CM2: f64 = 98_066.5;
/// kmol/h in mol/s.
const KMOL_H: f64 = 1.0 / 3.6;
/// What the rule allows: K, parts of a recycle in 100, the fuel gas's flow in 100, and mol% in it.
const ALLOWED: [f64; 4] = [5.0, 10.0, 5.0, 1.0];
/// What the rule allows between the two calculations: K, and parts of a flow.
const SECOND: [f64; 2] = [0.01, 1e-4];
/// And in the books: parts of what enters, and of the heat that enters a column.
const BOOKS: [f64; 2] = [1e-8, 1e-9];
/// The side coolers stand behind these trays of the first absorber, counted through both of its towers.
const COOLED_BEHIND: [f64; 2] = [2.0, 20.0];
const DESIGN_K: [&str; 7] = [
    "absorber_gas",
    "absorber_bottoms",
    "cooler_1_in",
    "cooler_2_in",
    "second_absorber_gas",
    "second_absorber_oil",
    "stripper_gas",
];
const DAY_K: [&str; 4] = [
    "absorber_gas",
    "second_absorber_gas",
    "second_absorber_oil",
    "stripper_gas",
];
const CONTENTS: [&str; 3] = ["propylene", "propane", "c4_and_heavier"];
const GROUPS: [(&str, &[&str]); 4] = [
    ("C2", &["ethylene", "ethane"]),
    ("C3", &["propylene", "propane"]),
    (
        "C4",
        &[
            "isobutene",
            "1-butene",
            "trans-2-butene",
            "cis-2-butene",
            "isobutane",
            "n-butane",
        ],
    ),
    ("hydrogen sulfide", &["hydrogen sulfide"]),
];

#[derive(Clone, Copy, PartialEq)]
enum Case {
    Design,
    Day,
}

impl Case {
    fn name(self) -> &'static str {
        match self {
            Self::Design => "design",
            Self::Day => "day",
        }
    }
}

type Printed = HashMap<(&'static str, &'static str), f64>;

static PRINTED: LazyLock<Printed> = LazyLock::new(|| {
    let rows = plant::figures().into_iter().filter_map(|f| {
        let case = f.case.strip_prefix("gas-plant/")?;
        let case = case.strip_prefix("bio-bio-").unwrap_or(case);
        ["design", "day", "ideal-stages"]
            .contains(&case)
            .then(|| ((case, f.quantity), f.value()))
    });
    rows.collect()
});

fn design(name: &str) -> f64 {
    PRINTED[&("design", name)]
}

fn day(name: &str) -> f64 {
    PRINTED[&("day", name)]
}

/// One line of FORL's own table: a cut has a boiling point in K and a gravity.
struct Flow {
    case: &'static str,
    stream: &'static str,
    substance: &'static str,
    cut: Option<[f64; 2]>,
    flow: f64,
}

static FLOWS: LazyLock<Vec<Flow>> = LazyLock::new(|| {
    let text = include_str!("../../../tests/fixtures/plant/bio_bio_flows.tsv");
    let rows = text.lines().skip(1).map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        let [case, stream, substance, boils, gravity, flow] = cells[..] else {
            panic!("{line}");
        };
        Flow {
            case,
            stream,
            substance,
            cut: boils
                .parse()
                .ok()
                .zip(gravity.parse().ok())
                .map(<[f64; 2]>::from),
            flow: flow.parse().unwrap(),
        }
    });
    rows.collect()
});

fn flows(case: &str, stream: &str) -> impl Iterator<Item = &'static Flow> {
    FLOWS
        .iter()
        .filter(move |f| f.case == case && f.stream == stream)
}

/// One way to fill what the thesis leaves open, and what is asked of the plant besides.
#[derive(Clone, Copy)]
struct Choice {
    /// By what the two washes are multiplied.
    wash: f64,
    oil: f64,
    /// Added to the temperature behind the reboiler, K.
    warmer_k: f64,
    /// The end of the range of efficiencies that is taken. Its middle without one.
    end: Option<&'static str>,
    /// One equilibrium stage in place of each column: the rule's rival.
    one: bool,
    /// The second absorber's ratio as the text prints it, not as the figure shows it.
    text: bool,
    /// Only as much gas at the compressor as the fuel gas has nitrogen for. Calculated after the answers were known.
    closes: bool,
    /// By what every feed is multiplied.
    times: f64,
}

const FORECAST: Choice = Choice {
    wash: 1.0,
    oil: 1.0,
    warmer_k: 0.0,
    end: None,
    one: false,
    text: false,
    closes: false,
    times: 1.0,
};

fn sum(list: &[f64]) -> f64 {
    list.iter().sum()
}

fn rms(misses: &[f64]) -> f64 {
    (misses.iter().map(|m| m * m).sum::<f64>() / misses.len() as f64).sqrt()
}

fn scaled(list: &[f64], by: f64) -> Vec<f64> {
    list.iter().map(|n| by * n).collect()
}

/// To a whole stage, at least one, halves upward.
fn rounded(number: f64) -> usize {
    (number + 0.5).floor().max(1.0) as usize
}

/// `n` numbers from one to another, or the middle if there is one only.
fn even(from: f64, to: f64, n: usize) -> Vec<f64> {
    if n == 1 {
        return vec![f64::midpoint(from, to)];
    }
    let each = (0..n).map(|i| from + (to - from) * i as f64 / (n - 1) as f64);
    each.collect()
}

struct Plant {
    case: Case,
    choice: Choice,
    names: Vec<&'static str>,
    /// Substances of the drum, the first absorber and the stripper. The second absorber knows the oil's cuts besides.
    mix: Hydrocarbons,
    wide: Hydrocarbons,
    /// mol/s.
    fresh: Vec<f64>,
    /// mol/s in the design. On the day moles for each mole of gas that enters.
    wash: Vec<f64>,
    oil: Vec<f64>,
    absorber_pa: Vec<f64>,
    second_pa: Vec<f64>,
    stripper_pa: Vec<f64>,
    coolers: Vec<(usize, f64)>,
}

/// A column that has settled, or the one stage in its place.
#[derive(Clone)]
struct Unit {
    kelvin: Vec<f64>,
    gas: Vec<f64>,
    liquid: Vec<f64>,
    column: Option<Settled>,
}

impl Unit {
    fn column(settled: Settled) -> Self {
        Self {
            kelvin: settled.kelvin.clone(),
            gas: settled.vapor[0].clone(),
            liquid: settled.bottoms().to_vec(),
            column: Some(settled),
        }
    }

    fn stage(split: &Split, mol_s: f64) -> Self {
        Self {
            kelvin: vec![split.kelvin],
            gas: scaled(&split.vapor_shares, split.vapor * mol_s),
            liquid: scaled(&split.liquid_shares, (1.0 - split.vapor) * mol_s),
            column: None,
        }
    }

    fn bottom_k(&self) -> f64 {
        self.kelvin[self.kelvin.len() - 1]
    }
}

struct Round {
    meets: Vec<f64>,
    up: Vec<f64>,
    down: Vec<f64>,
    wash: Vec<f64>,
    passes: Vec<f64>,
    absorber: Unit,
    stripper: Unit,
}

struct Outcome {
    plant: Plant,
    round: Round,
    oil: Vec<f64>,
    second: Unit,
    rounds: usize,
}

fn kelvin(name: &str) -> f64 {
    design(&format!("{name}_temperature")) + ZERO_C
}

fn drum_pa() -> f64 {
    design("drum_pressure") * KG_CM2
}

impl Plant {
    fn new(case: Case, choice: Choice) -> Self {
        let names: Vec<&str> = flows("design", "fresh").map(|f| f.substance).collect();
        let cuts = |stream| -> Vec<Cut> {
            let rows = flows(case.name(), stream);
            rows.filter_map(|f| {
                let [boils_k, gravity] = f.cut?;
                Some(Cut {
                    name: f.substance.to_owned(),
                    boils_k,
                    gravity,
                    kg_mol: 1e-3 * petroleum::molar_mass(boils_k, gravity),
                })
            })
            .collect()
        };
        let light = cuts("wash");
        let both: Vec<Cut> = light.iter().cloned().chain(cuts("oil")).collect();
        let mix = Hydrocarbons::with_cuts(&names, &light).unwrap();
        let wide = Hydrocarbons::with_cuts(&names, &both).unwrap();
        let of = |stream: &str, oils: &Hydrocarbons, by: f64| -> Vec<f64> {
            let held: HashMap<&str, f64> = flows(case.name(), stream)
                .map(|f| (f.substance, f.flow))
                .collect();
            let each = oils.names().map(|n| held.get(n).copied().unwrap_or(0.0));
            each.map(|n| by * n).collect()
        };
        let (washes, oils) = match case {
            Case::Design => (choice.times * KMOL_H, choice.times * KMOL_H),
            Case::Day => {
                let ratio = if choice.text {
                    day("second_absorber_ratio_in_the_text")
                } else {
                    day("second_absorber_ratio")
                };
                (day("absorber_ratio") / 100.0, ratio / 100.0)
            }
        };
        let mut fresh = of("fresh", &mix, choice.times * KMOL_H);
        if choice.closes {
            let nitrogen = names.iter().position(|n| *n == "nitrogen").unwrap();
            let found = day("fuel_gas_flow") * day("fuel_gas_nitrogen") / 100.0 * KMOL_H;
            fresh = scaled(&fresh, found / fresh[nitrogen]);
        }
        let part = |tower: &str| {
            let at = |end: &str| PRINTED[&("ideal-stages", format!("{tower}_{end}").as_str())];
            choice
                .end
                .map_or(f64::midpoint(at("least"), at("most")), at)
                / 100.0
        };
        let trays = design("absorber_trays_upper") + design("absorber_trays_lower");
        let stages = |wanted: usize| if choice.one { 1 } else { wanted };
        let first = stages(rounded(trays * part("primary_absorber")));
        let boiled = rounded(design("stripper_trays") * part("primary_stripper"));
        let pascal = |unit: &str, n: usize| {
            let at = |end: &str| design(&format!("{unit}_{end}_pressure")) * KG_CM2;
            even(at("top"), at("bottom"), n)
        };
        let behind = COOLED_BEHIND.iter().enumerate().map(|(i, tray)| {
            let row = rounded(tray / trays * first as f64) - 1;
            (row, kelvin(&format!("cooler_{}_out", i + 1)))
        });
        Self {
            case,
            choice,
            wash: of("wash", &mix, washes * choice.wash),
            oil: of("oil", &wide, oils * choice.oil),
            names,
            fresh,
            absorber_pa: pascal("absorber", first),
            second_pa: pascal(
                "second_absorber",
                stages(design("second_absorber_stages") as usize),
            ),
            stripper_pa: pascal("stripper", stages(boiled + 1)),
            coolers: if choice.one { vec![] } else { behind.collect() },
            mix,
            wide,
        }
    }

    fn places(&self, group: &str) -> Vec<usize> {
        let (_, members) = GROUPS.iter().find(|(name, _)| *name == group).unwrap();
        let place = |member: &&str| self.names.iter().position(|n| n == member).unwrap();
        members.iter().map(place).collect()
    }

    /// Substances with five carbon atoms or more, and all cuts.
    fn heavy(&self) -> Vec<usize> {
        let each = self.mix.atoms().enumerate();
        each.filter(|(_, atoms)| atoms.is_none_or(|[carbon, ..]| carbon > 4))
            .map(|(i, _)| i)
            .collect()
    }

    fn feed(
        &self,
        row: usize,
        moles: &[f64],
        kelvin: f64,
        pascal: f64,
    ) -> Result<Feed, ColumnError> {
        let split = self.mix.split(kelvin, pascal, moles)?;
        Ok(Feed::new(row, sum(moles), &split))
    }

    /// What the debutanizers' gasolines have more of C5 and heavier than the wash of this much gas and the feeds bring, mol/s. Below zero they have less.
    fn lacks(&self, up: f64) -> f64 {
        let gasolines =
            day("gasoline_of_the_first_debutanizer") + day("gasoline_of_the_second_debutanizer");
        let heavy = self.heavy();
        let held = |moles: &[f64]| heavy.iter().map(|i| moles[*i]).sum::<f64>();
        gasolines * (1.0 - day("c4_in_the_gasolines") / 100.0) * KMOL_H
            - held(&self.wash) * up
            - held(&self.fresh)
    }

    /// Drum, first absorber and stripper, once.
    fn part(&self, returned: &[f64], before: Option<&Round>) -> Result<Round, ColumnError> {
        let many = self.fresh.len();
        let (bottoms, stripped) = returned.split_at(many);
        let mut passes = vec![0.0; many];
        if let (Case::Day, Some(last)) = (self.case, before) {
            let lacks = self.lacks(sum(&last.up));
            if lacks > 0.0 {
                let held: f64 = self.heavy().iter().map(|i| self.wash[*i]).sum();
                passes = scaled(&self.wash, lacks / held);
            }
        }
        let meets = (0..many).map(|i| self.fresh[i] + bottoms[i] + stripped[i] + passes[i]);
        let meets: Vec<f64> = meets.collect();
        let drum = Unit::stage(
            &self.mix.split(kelvin("drum"), drum_pa(), &meets)?,
            sum(&meets),
        );
        let (up, down) = (drum.gas, drum.liquid);
        let wash = match self.case {
            Case::Design => self.wash.clone(),
            Case::Day => scaled(&self.wash, sum(&up)),
        };
        let absorber = self.absorb(&wash, &up, before)?;
        let stripper = self.strip(&down, before)?;
        Ok(Round {
            meets,
            up,
            down,
            wash,
            passes,
            absorber,
            stripper,
        })
    }

    fn absorb(
        &self,
        wash: &[f64],
        up: &[f64],
        before: Option<&Round>,
    ) -> Result<Unit, ColumnError> {
        let p = &self.absorber_pa;
        let feeds = vec![
            self.feed(0, wash, kelvin("wash"), p[0])?,
            self.feed(p.len() - 1, up, kelvin("drum"), drum_pa())?,
        ];
        if self.choice.one {
            return together(&self.mix, [wash, up], &feeds, p[0]);
        }
        let column = Column {
            oils: &self.mix,
            pascal: p,
            feeds,
            part: vec![1.0; p.len()],
            condenser: None,
            reboiler: None,
            coolers: self.coolers.clone(),
            open: vec![],
        };
        let gas = sum(up);
        let guess = Start {
            kelvin: vec![kelvin("wash") + 6.0; p.len()],
            vapor_mol_s: even(0.7 * gas, 0.95 * gas, p.len()),
            open: vec![],
            shares: None,
        };
        settle(&column, before.map(|b| &b.absorber), guess)
    }

    fn strip(&self, down: &[f64], before: Option<&Round>) -> Result<Unit, ColumnError> {
        let p = &self.stripper_pa;
        let boils = PRINTED[&(self.case.name(), "reboiler_temperature")];
        let boils = boils + ZERO_C + self.choice.warmer_k;
        if self.choice.one {
            return Ok(Unit::stage(&self.mix.split(boils, p[0], down)?, sum(down)));
        }
        let enters = kelvin("stripper_feed");
        let column = Column {
            oils: &self.mix,
            pascal: p,
            feeds: vec![self.feed(0, down, enters, p[0])?],
            part: vec![1.0; p.len()],
            condenser: None,
            reboiler: Some(Limit::BottomsAt(boils)),
            coolers: vec![],
            open: vec![],
        };
        let guess = Start {
            kelvin: even(enters + 3.0, boils, p.len()),
            vapor_mol_s: vec![0.5 * sum(down); p.len()],
            open: vec![],
            shares: None,
        };
        settle(&column, before.map(|b| &b.stripper), guess)
    }

    /// Goes round until no flow moves by more than 1 part in 10^10 of what comes in of the substance.
    fn run(self) -> Result<Outcome, ColumnError> {
        let all = sum(&self.fresh);
        let washes = match self.case {
            Case::Design => 1.0,
            Case::Day => 0.7 * all,
        };
        let first = self.fresh.iter().zip(&self.wash);
        let mut from: Vec<f64> = first.map(|(a, b)| 0.4 * a + washes * b + 1e-12).collect();
        from.extend(self.fresh.iter().map(|a| 0.3 * a + 1e-12));
        let scale = self.fresh.iter().map(|n| n + 1e-3 * all).cycle();
        let mut mixing = Mixing::default();
        let mut last: Option<Round> = None;
        for rounds in 1..=160 {
            let round = self.part(&from, last.as_ref())?;
            let to = round.absorber.liquid.iter().chain(&round.stripper.gas);
            let to: Vec<f64> = to.map(|n| n + 1e-12).collect();
            let moves = to.iter().zip(&from).zip(scale.clone());
            let change = moves.map(|((to, from), s)| ((to - from) / s).abs());
            let change = change.fold(0.0, f64::max);
            if change < 1e-10 {
                return self.finish(round, rounds);
            }
            from = if change > 0.05 {
                to
            } else {
                let near = to.clone();
                let mixed = mixing.next(&from, to);
                let each = mixed.iter().zip(&near);
                each.map(|(n, near)| n.clamp(0.5 * near, 2.0 * near))
                    .collect()
            };
            last = Some(round);
        }
        Err(ColumnError::NotSettled)
    }

    /// The second absorber, from which nothing goes back.
    fn finish(self, round: Round, rounds: usize) -> Result<Outcome, ColumnError> {
        let mut gas = round.absorber.gas.clone();
        gas.resize(self.oil.len(), 0.0);
        let oil = match self.case {
            Case::Design => self.oil.clone(),
            Case::Day => scaled(&self.oil, sum(&gas)),
        };
        let p = &self.second_pa;
        let states = [
            [round.absorber.kelvin[0], self.absorber_pa[0]],
            [kelvin("oil"), p[0]],
        ];
        let second = if self.choice.one {
            let feed = |moles: &[f64], [kelvin, pascal]: [f64; 2]| {
                let split = self.wide.split(kelvin, pascal, moles)?;
                Ok::<_, ColumnError>(Feed::new(0, sum(moles), &split))
            };
            let feeds = [feed(&oil, states[1])?, feed(&gas, states[0])?];
            together(&self.wide, [&oil, &gas], &feeds, p[0])?
        } else {
            Unit::column(reabsorb(&self.wide, [&gas, &oil], states, p)?)
        };
        Ok(Outcome {
            plant: self,
            round,
            oil,
            second,
            rounds,
        })
    }
}

/// Two streams on one stage, without heat from outside.
fn together(
    oils: &Hydrocarbons,
    streams: [&[f64]; 2],
    feeds: &[Feed],
    pascal: f64,
) -> Result<Unit, ColumnError> {
    let [a, b] = streams;
    let all: Vec<f64> = a.iter().zip(b).map(|(a, b)| a + b).collect();
    let watts: f64 = feeds.iter().map(|f| f.watts).sum();
    let split = oils.with_heat(watts / sum(&all), pascal, &all)?;
    Ok(Unit::stage(&split, sum(&all)))
}

/// From the last round's answer if there is one, else from a guess.
fn settle(column: &Column, last: Option<&Unit>, guess: Start) -> Result<Unit, ColumnError> {
    let last = last.and_then(|unit| unit.column.as_ref());
    let settled = match last.map(|last| column.run(last.start(), 1e-9)) {
        Some(Ok(settled)) => settled,
        _ => column.run(guess, 1e-9)?,
    };
    Ok(Unit::column(settled))
}

type Numbers = HashMap<String, f64>;

impl Outcome {
    /// Temperatures in °C, flows in kmol/h, contents in mol%, heats in MJ/h and parts of the fresh feeds, under the names of the second calculation's table.
    fn numbers(&self) -> Numbers {
        let (plant, round, second) = (&self.plant, &self.round, &self.second);
        let (absorber, stripper) = (&round.absorber, &round.stripper);
        let held = |moles: &[f64], list: &[usize]| list.iter().map(|i| moles[*i]).sum::<f64>();
        let mut found = Numbers::new();
        let mut put = |name: String, value: f64| found.insert(name, value);
        let mut warm =
            |name: &str, kelvin: f64| put(format!("{name}_temperature"), kelvin - ZERO_C);
        warm("absorber_gas", absorber.kelvin[0]);
        warm("absorber_bottoms", absorber.bottom_k());
        warm("second_absorber_gas", second.kelvin[0]);
        warm("second_absorber_oil", second.bottom_k());
        for (i, (row, _)) in plant.coolers.iter().enumerate() {
            warm(&format!("cooler_{}_in", i + 1), absorber.kelvin[*row]);
        }
        let megajoule_h = |w: f64| 3.6e-3 * w;
        if let (Some(absorber), Some(column)) = (&absorber.column, &stripper.column) {
            warm("stripper_gas", stripper.kelvin[0]);
            for (i, w) in absorber.cooled_w.iter().enumerate() {
                put(format!("cooler_{}_heat", i + 1), megajoule_h(*w));
            }
            let given = column.given_w[column.given_w.len() - 1];
            put("reboiler_heat".to_owned(), megajoule_h(given));
            let watts = |kelvin: f64, pascal: f64| {
                let split = plant.mix.split(kelvin, pascal, &round.down).unwrap();
                sum(&round.down) * split.j_mol
            };
            let warmed = watts(kelvin("stripper_feed"), plant.stripper_pa[0])
                - watts(kelvin("drum"), drum_pa());
            put("preheater_heat".to_owned(), megajoule_h(warmed));
        }
        for (stream, moles) in [
            ("absorber_bottoms", &absorber.liquid),
            ("stripper_gas", &stripper.gas),
        ] {
            for (group, _) in GROUPS {
                let ix = plant.places(group);
                let name = format!("{stream}_{}_part", group.replace(' ', "_").to_lowercase());
                put(name, held(moles, &ix) / held(&plant.fresh, &ix));
            }
        }
        for (name, moles) in [
            ("drum_gas", &round.up),
            ("drum_liquid", &round.down),
            ("absorber_gas", &absorber.gas),
            ("absorber_bottoms", &absorber.liquid),
            ("stripper_gas", &stripper.gas),
            ("stripper_bottoms", &stripper.liquid),
            ("wash", &round.wash),
            ("oil", &self.oil),
            ("fuel_gas", &second.gas),
            ("rich_oil", &second.liquid),
        ] {
            put(format!("{name}_flow"), sum(moles) / KMOL_H);
        }
        let (c3, c4, heavy) = (plant.places("C3"), plant.places("C4"), plant.heavy());
        let nitrogen = plant.names.iter().position(|n| *n == "nitrogen").unwrap();
        // The second absorber's gas holds a trace of the oil's cuts too.
        let fuel = &second.gas;
        let oils: f64 = fuel[plant.fresh.len()..].iter().sum();
        let of = |moles: f64| 100.0 * moles / sum(fuel);
        for (name, moles) in [
            ("propylene", fuel[c3[0]]),
            ("propane", fuel[c3[1]]),
            ("c4", held(fuel, &c4)),
            (
                "c4_and_heavier",
                held(fuel, &c4) + held(fuel, &heavy) + oils,
            ),
            ("nitrogen", fuel[nitrogen]),
        ] {
            put(format!("fuel_gas_{name}"), of(moles));
        }
        for (name, ix) in [("c3", &c3), ("c4", &c4)] {
            let first = held(&absorber.liquid, ix) / (held(&round.up, ix) + held(&round.wash, ix));
            let after = held(&second.liquid, ix) / (held(&absorber.gas, ix) + held(&self.oil, ix));
            put(format!("absorber_{name}_recovered"), 100.0 * first);
            put(format!("second_absorber_{name}_recovered"), 100.0 * after);
            put(
                format!("stripper_bottoms_{name}"),
                held(&stripper.liquid, ix) / KMOL_H,
            );
        }
        if plant.case == Case::Day {
            let lacks = plant.lacks(sum(&round.up)) / KMOL_H;
            put("gasoline_lacking".to_owned(), lacks);
            put(
                "gasoline_past_the_absorber".to_owned(),
                sum(&round.passes) / KMOL_H,
            );
        }
        found
    }
}

fn outcome(case: Case, choice: Choice) -> Outcome {
    Plant::new(case, choice).run().unwrap()
}

static DESIGN: LazyLock<Outcome> = LazyLock::new(|| outcome(Case::Design, FORECAST));
static DAY: LazyLock<Outcome> = LazyLock::new(|| outcome(Case::Day, FORECAST));

/// Misses of the named temperatures, K.
fn warmer(found: &Numbers, case: Case, names: &[&str]) -> Vec<f64> {
    let each = names.iter().map(|name| format!("{name}_temperature"));
    each.map(|name| found[&name] - PRINTED[&(case.name(), name.as_str())])
        .collect()
}

/// The misses of an author's simulator or of a copy, whose temperatures stand in the table of figures.
fn others(of: impl Fn(&str) -> f64, case: Case, names: &[&str]) -> Vec<f64> {
    let each = names.iter().map(|name| format!("{name}_temperature"));
    each.map(|name| of(&name) - PRINTED[&(case.name(), name.as_str())])
        .collect()
}

#[test]
fn the_designs_seven_temperatures_hold() {
    let found = DESIGN.numbers();
    let ours = warmer(&found, Case::Design, &DESIGN_K);
    // A plant without columns: each top as warm as the liquid that comes there, each bottom as warm as the gas, a cooler's inlet as warm as the wash.
    let (wash, oil) = (design("wash_temperature"), design("oil_temperature"));
    let without = [
        wash,
        design("drum_temperature"),
        wash,
        wash,
        oil,
        wash,
        design("stripper_feed_temperature"),
    ];
    let printed = DESIGN_K.map(|name| design(&format!("{name}_temperature")));
    let rival: Vec<f64> = without.iter().zip(&printed).map(|(r, p)| r - p).collect();
    let authors = others(
        |name| design(&format!("simulated_{name}")),
        Case::Design,
        &DESIGN_K,
    );
    for (i, name) in DESIGN_K.iter().enumerate() {
        println!(
            "number design {name}_temperature forl {:.2} rival {:.2} authors {:.2} printed {} miss {:+.2}",
            ours[i] + printed[i],
            without[i],
            authors[i] + printed[i],
            printed[i],
            ours[i]
        );
    }
    let (ours, rival, authors) = (rms(&ours), rms(&rival), rms(&authors));
    println!(
        "verdict design-temperatures miss {ours:.3} K allowed {} without-columns {rival:.3} authors {authors:.3}",
        ALLOWED[0]
    );
    // Judgment 1 holds, and the forecast had said that it would probably fail.
    assert!(ours < ALLOWED[0] && ours < rival);
    // The author's simulator stays nearer.
    assert!(authors < ours);

    // What made me expect a failure: FORL's side coolers and preheater take twice the printed heat, the reboiler gives what is printed.
    for (name, printed) in [
        ("cooler_1_heat", design("cooler_1_heat")),
        ("cooler_2_heat", design("cooler_2_heat") / 1e3),
        ("preheater_heat", design("preheater_heat") / 1e3),
        ("reboiler_heat", design("reboiler_heat") / 1e3),
    ] {
        println!(
            "number design {name} forl {:.1} printed {printed:.1} MJ/h, {:.2} times",
            found[name],
            found[name] / printed
        );
    }
}

/// The design's two recycles, C2, C3, C4 and hydrogen sulfide of each, as parts in 100 of what the fresh feeds bring of them.
fn recycles(found: &Numbers) -> Vec<f64> {
    let mut misses = vec![];
    for stream in ["absorber bottoms", "stripper gas"] {
        for (group, _) in GROUPS {
            let ix = DESIGN.plant.places(group);
            let fresh: f64 = ix.iter().map(|i| DESIGN.plant.fresh[*i]).sum::<f64>() / KMOL_H;
            let printed = flows("design", stream)
                .find(|f| f.substance == group)
                .unwrap()
                .flow;
            let name = format!("{stream} {group} part")
                .replace(' ', "_")
                .to_lowercase();
            misses.push(100.0 * (found[&name] - printed / fresh));
        }
    }
    misses
}

#[test]
fn the_designs_recycles_hold() {
    let one = outcome(
        Case::Design,
        Choice {
            one: true,
            ..FORECAST
        },
    );
    let (found, stage) = (DESIGN.numbers(), one.numbers());
    let (ours, rival) = (recycles(&found), recycles(&stage));
    let streams = ["absorber_bottoms", "stripper_gas"];
    let names = streams.iter().flat_map(|s| {
        GROUPS
            .iter()
            .map(move |(g, _)| format!("{s}_{g}").replace(' ', "_"))
    });
    for ((name, ours), rival) in names.zip(&ours).zip(&rival) {
        println!("number design {name} miss {ours:+.2} in 100, one stage {rival:+.1}");
    }
    let (ours, rival) = (rms(&ours), rms(&rival));
    println!(
        "verdict design-recycles miss {ours:.3} in 100 allowed {} one-stage {rival:.1}",
        ALLOWED[1]
    );
    // Judgment 2 holds.
    assert!(ours < ALLOWED[1] && ours < rival);
    for name in [
        "drum_gas",
        "absorber_gas",
        "fuel_gas",
        "absorber_bottoms",
        "stripper_gas",
        "stripper_bottoms",
    ] {
        let name = format!("{name}_flow");
        println!(
            "number design {name} forl {:.1} printed {} kmol/h",
            found[&name],
            design(&name)
        );
    }
    for name in [
        "absorber_c3",
        "absorber_c4",
        "second_absorber_c3",
        "second_absorber_c4",
    ] {
        let name = format!("{name}_recovered");
        println!(
            "number design {name} forl {:.1} printed {} in 100",
            found[&name],
            design(&name)
        );
    }
}

#[test]
fn the_days_fuel_gas_fails() {
    let found = DAY.numbers();
    let printed = CONTENTS.map(|name| day(&format!("fuel_gas_{name}")));
    let miss = |of: &dyn Fn(&str) -> f64| -> Vec<f64> {
        let each = CONTENTS.iter().zip(&printed);
        each.map(|(name, printed)| of(name) - printed).collect()
    };
    let ours = miss(&|name| found[&format!("fuel_gas_{name}")]);
    let authors = miss(&|name| day(&format!("simulated_fuel_gas_{name}")));
    // Of each substance the same part of the fresh feed goes to the fuel gas as designed.
    let copied = |name: &str| {
        let name = name.replace("c4_and_heavier", "C4 and heavier");
        let mut rows = flows("day", "copy of the design");
        rows.find(|f| f.substance == name).unwrap().flow
    };
    let copy = miss(&|name| 100.0 * copied(name) / copied("all"));
    // Nothing above C2 reaches the fuel gas.
    let sharp = miss(&|_| 0.0);
    for (i, name) in CONTENTS.iter().enumerate() {
        println!(
            "number day fuel_gas_{name} forl {:.2} copy {:.2} authors {:.2} measured {:.2} miss {:+.2}",
            ours[i] + printed[i],
            copy[i] + printed[i],
            authors[i] + printed[i],
            printed[i],
            ours[i]
        );
    }
    let flow = 100.0 * (found["fuel_gas_flow"] / day("fuel_gas_flow") - 1.0);
    println!(
        "verdict day-flow miss {flow:+.2} in 100 allowed {} forl {:.1} copy {:.1} authors {} measured {}",
        ALLOWED[2],
        found["fuel_gas_flow"],
        copied("all"),
        day("simulated_fuel_gas_flow"),
        day("fuel_gas_flow")
    );
    // The rule says C4, and the thesis's figure counts C4 and everything heavier. With C4 alone FORL misses by more.
    let alone = found["fuel_gas_c4"] - printed[2];
    let alone = rms(&[ours[0], ours[1], alone]);
    let [ours, copy, sharp, authors] = [ours, copy, sharp, authors].map(|m| rms(&m));
    println!(
        "verdict day-contents miss {ours:.3} mol% allowed {} copy {copy:.3} sharp-cut {sharp:.3} authors {authors:.3} with-c4-alone {alone:.3}",
        ALLOWED[3]
    );
    // Judgment 3 fails on both counts, although it beats both rivals. The row stays at level 1.
    assert!(flow > ALLOWED[2] && ours > ALLOWED[3] && alone > ALLOWED[3]);
    assert!(ours < copy && ours < sharp);
    assert!(authors < ALLOWED[3]);
}

#[test]
fn the_days_four_temperatures_hold() {
    let found = DAY.numbers();
    let ours = warmer(&found, Case::Day, &DAY_K);
    let copy = others(design, Case::Day, &DAY_K);
    let authors = others(|name| day(&format!("simulated_{name}")), Case::Day, &DAY_K);
    for (i, name) in DAY_K.iter().enumerate() {
        let measured = day(&format!("{name}_temperature"));
        println!(
            "number day {name}_temperature forl {:.2} copy {:.2} authors {:.2} measured {measured} miss {:+.2}",
            ours[i] + measured,
            copy[i] + measured,
            authors[i] + measured,
            ours[i]
        );
    }
    let [ours, copy, authors] = [ours, copy, authors].map(|m| rms(&m));
    println!(
        "verdict day-temperatures miss {ours:.3} K allowed {} copy {copy:.3} authors {authors:.3}",
        ALLOWED[0]
    );
    // Judgment 4 holds.
    assert!(ours < ALLOWED[0] && ours < copy);
    for name in [
        "absorber_c3",
        "absorber_c4",
        "second_absorber_c3",
        "second_absorber_c4",
    ] {
        let name = format!("{name}_recovered");
        println!(
            "number day {name} forl {:.1} authors {} in 100",
            found[&name],
            day(&format!("simulated_{name}"))
        );
    }
    println!(
        "number day stripper_bottoms_flow forl {:.0} measured {} kmol/h",
        found["stripper_bottoms_flow"],
        day("stripper_bottoms_flow")
    );
    for (group, plants) in [("c3", "C3"), ("c4", "C4")] {
        let sold = ["first", "second"].map(|n| day(&format!("{group}_of_the_{n}_depropanizer")));
        println!(
            "number day {plants} forl {:.1} in the stripper's bottoms, products measured {:.1} kmol/h",
            found[&format!("stripper_bottoms_{group}")],
            sum(&sold)
        );
    }
}

/// Nitrogen passes through this plant: hardly any of it dissolves. So the fuel gas must hold what the feeds bring.
#[test]
fn the_days_own_measurements_lose_nitrogen() {
    let fed = |plant: &Plant| {
        let nitrogen = plant.names.iter().position(|n| *n == "nitrogen").unwrap();
        plant.fresh[nitrogen] / KMOL_H
    };
    let found = |case: Case| {
        let of = |name: &str| PRINTED[&(case.name(), name)];
        of("fuel_gas_flow") * of("fuel_gas_nitrogen") / 100.0
    };
    let [as_designed, measured] = [&*DESIGN, &*DAY].map(|o| found(o.plant.case) / fed(&o.plant));
    println!(
        "number nitrogen found for each mole fed: design {as_designed:.3}, day {measured:.3} ({:.1} of {:.1} kmol/h)",
        found(Case::Day),
        fed(&DAY.plant)
    );
    assert!((as_designed - 1.0).abs() < 0.01 && measured < 0.85);

    // Calculated when the answers were known, so no forecast: with only as much gas as the nitrogen allows the flow comes nearer, and nothing else does.
    let closes = outcome(
        Case::Day,
        Choice {
            closes: true,
            ..FORECAST
        },
    );
    let numbers = closes.numbers();
    let flow = 100.0 * (numbers["fuel_gas_flow"] / day("fuel_gas_flow") - 1.0);
    let kelvin = rms(&warmer(&numbers, Case::Day, &DAY_K));
    let contents = CONTENTS.map(|name| {
        let name = format!("fuel_gas_{name}");
        numbers[&name] - day(&name)
    });
    println!(
        "number with the nitrogen closed the flow misses {flow:+.2} in 100, the temperatures {kelvin:.2} K, the contents {:.2} mol%",
        rms(&contents)
    );
    let stamped = DAY.numbers();
    let before = 100.0 * (stamped["fuel_gas_flow"] / day("fuel_gas_flow") - 1.0);
    assert!(flow.abs() < before.abs() / 2.0);
    assert!(rms(&contents) > ALLOWED[3]);
    // On the stamped day no gasoline goes past the first absorber, because the measured gasolines have less than wash and feeds bring.
    println!(
        "number the day's gasolines lack {:.1} kmol/h of what wash and feeds bring",
        -stamped["gasoline_lacking"]
    );
    assert!(stamped["gasoline_lacking"] < 0.0 && sum(&DAY.round.passes) == 0.0);
}

/// The columns of the second calculation's table.
fn reference() -> HashMap<&'static str, Numbers> {
    let text = include_str!("../../../tests/fixtures/plant/bio_bio_reference.tsv");
    let mut lines = text.lines().map(|l| l.split('\t').collect::<Vec<_>>());
    let head = lines.next().unwrap();
    let mut columns: HashMap<&str, Numbers> =
        head[1..].iter().map(|c| (*c, Numbers::new())).collect();
    for cells in lines {
        for (column, cell) in head[1..].iter().zip(&cells[1..]) {
            if let Ok(value) = cell.parse() {
                let into = columns.get_mut(column).unwrap();
                into.insert(cells[0].to_owned(), value);
            }
        }
    }
    columns
}

/// The largest difference between two sets of numbers: temperatures in K, and all others as parts of the reference.
fn apart(found: &Numbers, there: &Numbers) -> [f64; 2] {
    let mut most = [0.0_f64; 2];
    assert_eq!(found.len(), there.len());
    for (name, number) in found {
        let value = there[name];
        // The table has six decimals.
        let gap = ((number - value).abs() - 5e-7).max(0.0);
        if gap == 0.0 {
            continue;
        }
        let i = usize::from(!name.ends_with("_temperature"));
        most[i] = most[i].max(if i == 0 { gap } else { gap / value.abs() });
    }
    most
}

#[test]
fn the_second_calculation_agrees_and_so_does_each_other_choice() {
    let reference = reference();
    let ways = [
        (
            "one_stage",
            Choice {
                one: true,
                ..FORECAST
            },
        ),
        (
            "wash_less",
            Choice {
                wash: 0.9,
                ..FORECAST
            },
        ),
        (
            "wash_more",
            Choice {
                wash: 1.1,
                ..FORECAST
            },
        ),
        (
            "oil_less",
            Choice {
                oil: 0.9,
                ..FORECAST
            },
        ),
        (
            "oil_more",
            Choice {
                oil: 1.1,
                ..FORECAST
            },
        ),
        (
            "reboiler_cooler",
            Choice {
                warmer_k: -5.0,
                ..FORECAST
            },
        ),
        (
            "reboiler_warmer",
            Choice {
                warmer_k: 5.0,
                ..FORECAST
            },
        ),
        (
            "few_stages",
            Choice {
                end: Some("least"),
                ..FORECAST
            },
        ),
        (
            "many_stages",
            Choice {
                end: Some("most"),
                ..FORECAST
            },
        ),
        (
            "oil_of_the_text",
            Choice {
                text: true,
                ..FORECAST
            },
        ),
        (
            "nitrogen_closes",
            Choice {
                closes: true,
                ..FORECAST
            },
        ),
    ];
    let mut jobs = vec![
        ("design".to_owned(), Case::Design, FORECAST),
        ("day".to_owned(), Case::Day, FORECAST),
    ];
    for (name, choice) in ways {
        for case in [Case::Design, Case::Day] {
            // Two of them are the day's alone.
            if case == Case::Day || !(choice.text || choice.closes) {
                jobs.push((format!("{}/{name}", case.name()), case, choice));
            }
        }
    }
    // Interaction coefficients between hydrocarbons are in the second calculation alone.
    let alone = reference.keys().filter(|name| name.ends_with("/all_pairs"));
    assert_eq!(reference.len(), jobs.len() + alone.count());
    let mut most = [0.0_f64; 2];
    let mut compared = 0;
    for some in jobs.chunks(4) {
        let running = some.iter().map(|(name, case, choice)| {
            let (case, choice) = (*case, *choice);
            let job = std::thread::spawn(move || outcome(case, choice));
            (name, case, choice, job)
        });
        for (name, case, choice, job) in running.collect::<Vec<_>>() {
            let outcome = job.join().unwrap();
            let found = outcome.numbers();
            let gaps = apart(&found, &reference[name.as_str()]);
            compared += found.len();
            let names: &[&str] = match (case, choice.one) {
                (Case::Design, false) => &DESIGN_K,
                (Case::Design, true) => &[
                    "absorber_gas",
                    "absorber_bottoms",
                    "second_absorber_gas",
                    "second_absorber_oil",
                ],
                (Case::Day, false) => &DAY_K,
                (Case::Day, true) => &DAY_K[..3],
            };
            let kelvin = rms(&warmer(&found, case, names));
            let rest = if case == Case::Design {
                format!("{:.1} in 100 of the recycles", rms(&recycles(&found)))
            } else {
                let contents = CONTENTS.map(|name| {
                    let name = format!("fuel_gas_{name}");
                    found[&name] - day(&name)
                });
                let flow = 100.0 * (found["fuel_gas_flow"] / day("fuel_gas_flow") - 1.0);
                // No choice saves the fuel gas's contents.
                assert!(rms(&contents) > ALLOWED[3], "{name}");
                format!("{flow:+.1} in 100 of the flow, {:.2} mol%", rms(&contents))
            };
            println!(
                "number {name} misses {kelvin:.2} K, {rest}; second calculation {:.1e} K and {:.1e}, {} rounds",
                gaps[0], gaps[1], outcome.rounds
            );
            most = [most[0].max(gaps[0]), most[1].max(gaps[1])];
        }
    }
    println!(
        "verdict second-calculation {:.1e} K and {:.1e} of a number in {compared} numbers, allowed {} and {}",
        most[0], most[1], SECOND[0], SECOND[1]
    );
    assert!(most[0] < SECOND[0] && most[1] < SECOND[1]);
}

/// Heat of a flow above the ideal gases at 25 °C, W.
fn watts(oils: &Hydrocarbons, moles: &[f64], kelvin: f64, pascal: f64, side: Side) -> f64 {
    let mol_s = sum(moles);
    mol_s
        * oils
            .phase(kelvin, pascal, &scaled(moles, 1.0 / mol_s), side)
            .unwrap()
            .j_mol
}

/// What a column lacks in its books: substances as parts of what enters, and heat as a part of the heat that enters.
fn gaps(oils: &Hydrocarbons, unit: &Unit, pascal: &[f64], feeds: &[(&[f64], f64)]) -> [f64; 2] {
    let column = unit.column.as_ref().unwrap();
    let all: f64 = feeds.iter().map(|(moles, _)| sum(moles)).sum();
    let gap = (0..unit.gas.len()).map(|i| {
        let enters: f64 = feeds.iter().map(|(moles, _)| moles[i]).sum();
        (enters - unit.gas[i] - unit.liquid[i]).abs() / all
    });
    let last = pascal.len() - 1;
    let leaves = watts(oils, &unit.gas, unit.kelvin[0], pascal[0], Side::Vapor)
        + watts(
            oils,
            &unit.liquid,
            unit.bottom_k(),
            pascal[last],
            Side::Liquid,
        );
    let (given, cooled) = (sum(&column.given_w), sum(&column.cooled_w));
    let brought: f64 = feeds.iter().map(|(_, w)| w).sum();
    let enters = feeds.iter().map(|(_, w)| w.abs()).sum::<f64>() + given.max(0.0);
    [
        gap.fold(0.0, f64::max),
        (brought + given - cooled - leaves).abs() / enters,
    ]
}

#[test]
fn the_books_close_over_the_loop_and_each_column() {
    for (name, one) in [("design", &*DESIGN), ("day", &*DAY)] {
        let (plant, round) = (&one.plant, &one.round);
        let many = plant.fresh.len();
        let heat = |oils: &Hydrocarbons, moles: &[f64], kelvin: f64, pascal: f64| {
            sum(moles) * oils.split(kelvin, pascal, moles).unwrap().j_mol
        };
        let (first, second, strip) = (&plant.absorber_pa, &plant.second_pa, &plant.stripper_pa);
        let mut gas = round.absorber.gas.clone();
        gas.resize(one.oil.len(), 0.0);
        let columns = [
            gaps(
                &plant.mix,
                &round.absorber,
                first,
                &[
                    (
                        &round.wash,
                        heat(&plant.mix, &round.wash, kelvin("wash"), first[0]),
                    ),
                    (
                        &round.up,
                        watts(
                            &plant.mix,
                            &round.up,
                            kelvin("drum"),
                            drum_pa(),
                            Side::Vapor,
                        ),
                    ),
                ],
            ),
            gaps(
                &plant.wide,
                &one.second,
                second,
                &[
                    (
                        &one.oil,
                        heat(&plant.wide, &one.oil, kelvin("oil"), second[0]),
                    ),
                    (
                        &gas,
                        heat(&plant.wide, &gas, round.absorber.kelvin[0], first[0]),
                    ),
                ],
            ),
            gaps(
                &plant.mix,
                &round.stripper,
                strip,
                &[(
                    &round.down,
                    heat(&plant.mix, &round.down, kelvin("stripper_feed"), strip[0]),
                )],
            ),
        ];
        // The drum, and everything that comes to the plant and leaves it.
        let met = sum(&round.meets);
        let drum = (0..many).map(|i| (round.meets[i] - round.up[i] - round.down[i]).abs() / met);
        let enters = |i: usize| plant.fresh[i] + round.wash[i] + round.passes[i] + one.oil[i];
        let leaves = |i: usize| one.second.gas[i] + one.second.liquid[i] + round.stripper.liquid[i];
        let all: f64 = (0..many).map(enters).sum();
        let whole = (0..many).map(|i| (enters(i) - leaves(i)).abs() / all);
        let (drum, whole) = (drum.fold(0.0, f64::max), whole.fold(0.0, f64::max));
        let substance = columns.iter().map(|c| c[0]).fold(drum.max(whole), f64::max);
        let warm = columns.iter().map(|c| c[1]).fold(0.0, f64::max);
        println!(
            "verdict books-{name} substances {substance:.1e} of what enters, allowed {:.0e}, heat {warm:.1e}, allowed {:.0e}, the loop alone {whole:.1e}",
            BOOKS[0], BOOKS[1]
        );
        assert!(substance < BOOKS[0] && warm < BOOKS[1]);
        // The reboiler is as warm as it was told.
        let told = PRINTED[&(name, "reboiler_temperature")] + ZERO_C;
        assert!((round.stripper.bottom_k() - told).abs() < 1e-6);
    }
}

#[test]
fn twice_the_feeds_make_twice_every_flow_at_the_same_temperatures() {
    for (case, one) in [(Case::Design, &*DESIGN), (Case::Day, &*DAY)] {
        let choice = Choice {
            times: 2.0,
            ..FORECAST
        };
        let double = outcome(case, choice);
        let units = |o: &Outcome| {
            [
                o.round.absorber.clone(),
                o.round.stripper.clone(),
                o.second.clone(),
            ]
        };
        let (mut kelvin, mut flow) = (0.0_f64, 0.0_f64);
        let all = sum(&one.plant.fresh);
        for (a, b) in units(&double).iter().zip(&units(one)) {
            for (a, b) in a.kelvin.iter().zip(&b.kelvin) {
                kelvin = kelvin.max((a - b).abs());
            }
            for (a, b) in a
                .gas
                .iter()
                .chain(&a.liquid)
                .zip(b.gas.iter().chain(&b.liquid))
            {
                flow = flow.max((a / 2.0 - b).abs() / all);
            }
        }
        println!(
            "number {} twice the feeds {kelvin:.1e} K {flow:.1e} of the feeds",
            case.name()
        );
        assert!(kelvin < 1e-5 && flow < 1e-8);
    }
}

#[test]
fn more_wash_leaves_less_c3_in_the_fuel_gas() {
    for case in [Case::Design, Case::Day] {
        let c3 = [0.9, 1.0, 1.1].map(|wash| {
            let found = outcome(case, Choice { wash, ..FORECAST }).numbers();
            found["fuel_gas_propylene"] + found["fuel_gas_propane"]
        });
        println!(
            "number {} C3 in the fuel gas with 0.9, 1 and 1.1 of the wash: {:.2}, {:.2}, {:.2} mol%",
            case.name(),
            c3[0],
            c3[1],
            c3[2]
        );
        assert!(c3[0] > c3[1] && c3[1] > c3[2]);
    }
}

#[test]
fn a_wash_too_small_to_be_calculated_is_refused() {
    let small = Choice {
        wash: 1e-3,
        ..FORECAST
    };
    let error = Plant::new(Case::Design, small).run().err().unwrap();
    println!(
        "number a thousandth of the wash is refused with {:?}: {error}",
        error.refusal_code()
    );
    // The first absorber's top has no liquid left.
    assert_eq!(
        (error.refusal_code(), &error),
        (Some(106), &ColumnError::DryStage(0))
    );

    // A reboiler without a temperature, and one hotter than the equation of state was tried.
    let plant = Plant::new(Case::Design, FORECAST);
    let feed = plant.feed(
        0,
        &DESIGN.round.down,
        kelvin("stripper_feed"),
        plant.stripper_pa[0],
    );
    let column = |boils| Column {
        oils: &plant.mix,
        pascal: &plant.stripper_pa,
        feeds: vec![feed.clone().unwrap()],
        part: vec![1.0; plant.stripper_pa.len()],
        condenser: None,
        reboiler: Some(Limit::BottomsAt(boils)),
        coolers: vec![],
        open: vec![],
    };
    let start = || DESIGN.round.stripper.column.as_ref().unwrap().start();
    for boils in [0.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            column(boils).run(start(), 1e-9),
            Err(ColumnError::InvalidOperation)
        );
    }
    // The equation of state goes to 620 K.
    let hot = column(700.0).run(start(), 1e-9).unwrap_err();
    assert_eq!(hot.refusal_code(), Some(106), "{hot}");
    let mut colder = column(380.0);
    colder.coolers = vec![(3, 200.0)];
    let cold = colder.run(start(), 1e-9).unwrap_err();
    assert_eq!(cold.refusal_code(), Some(106), "{cold}");
}
