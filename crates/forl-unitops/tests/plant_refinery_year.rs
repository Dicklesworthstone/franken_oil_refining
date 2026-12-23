//! Does FORL know what a whole refinery's crude became in a year?
//!
//! The forecast for the refinery of Taranto stood on RC-33.27 before the streams of its block diagram of 2005 were read. It knows the crude: 70%
//! from Italy, taken as Val d'Agri, and the rest by the origins that another file prints. It is cut at the temperatures of another refinery,
//! because Taranto prints none. The rivals are the mean of the 37 crudes of `plant_crude_cuts` at the same temperatures, and a third each of light,
//! middle and bottom.
//!
//! The forecast fails: it is worse than both rivals. FORL has no such step in `src`, so the sums stand here, and
//! `scripts/plant/refinery_year_reference.py` does them a second time. Lines that begin with `number` or `verdict` go into the log of
//! `scripts/e2e/rc_33_refinery_year.sh`.
mod plant;

use std::collections::BTreeMap;

const CUTS: usize = 21;
const GROUPS: [&str; 6] = [
    "gas_and_naphtha",
    "kerosene",
    "gas_oil",
    "atmospheric_residue",
    "vacuum_gas_oil",
    "vacuum_residue",
];
/// °C, where the towers of Sarroch part their products.
const BORDERS: [f64; 4] = [165.0, 250.0, 380.0, 560.0];
/// wt% of the crude, as posted on the bead at 11:56:41 UTC on 2026-12-23.
const POSTED: [f64; 6] = [25.58, 15.67, 20.39, 38.35, 24.94, 13.41];
const HABIT: [f64; 6] = [
    100.0 / 3.0,
    100.0 / 9.0,
    200.0 / 9.0,
    100.0 / 3.0,
    50.0 / 3.0,
    50.0 / 3.0,
];
const SOVIET: [&str; 12] = [
    "Urals",
    "Kazakh1",
    "Kazakh2",
    "CPC1",
    "CPC2",
    "LSCO",
    "Azeri L",
    "Varandey",
    "Cheleken",
    "Caspian H",
    "Kumkol",
    "Bozachi",
];
/// The cuts of the new unit, from light to heavy, after its light naphtha and gas.
const NEW_UNIT: [&str; 6] = [
    "heavy_naphtha",
    "kerosene",
    "gas_oil",
    "light_vacuum_gas_oil",
    "heavy_vacuum_gas_oil",
    "residue",
];

/// wt% in each cut.
type Cuts = [f64; CUTS];

#[derive(Debug, PartialEq)]
enum Refusal {
    /// The parts of a blend add up to this and not to one.
    Shares(f64),
    /// No crude was measured from there.
    Origin(String),
    /// A border below zero, or more than one closed cut past the last measured one.
    Border(f64),
}

struct Crudes {
    /// °C, where each cut but the last ends.
    ends: Vec<f64>,
    cuts: BTreeMap<&'static str, Cuts>,
    /// Density in g/cm³ and sulfur in wt% of the whole crude.
    whole: BTreeMap<&'static str, [f64; 2]>,
    /// wt% of sulfur in each cut.
    sulfur: BTreeMap<&'static str, Cuts>,
}

fn crudes() -> Crudes {
    let table = include_str!("../../../tests/fixtures/plant/crude_cuts.tsv");
    let rows = |quantity: &'static str| {
        let rows = table.lines().map(|l| l.split('\t').collect::<Vec<_>>());
        rows.filter(move |r| r[2] == quantity)
            .map(|r| (r[1], r[4].split(' ').collect::<Vec<_>>()))
    };
    let number = |cell: &str| cell.replace(',', ".").parse::<f64>().ok();
    let ends = |cells: &[&'static str]| -> Vec<[f64; 2]> {
        let pair = |c: &&str| {
            let (a, b) = c.split_once('-').unwrap();
            [a, b].map(|t| t.parse().unwrap_or(f64::INFINITY))
        };
        cells.iter().map(pair).collect()
    };
    let mut yields = rows("yield");
    let wide = ends(&yields.next().unwrap().1);
    let cuts: BTreeMap<_, Cuts> = yields
        .map(|(name, cells)| (name, std::array::from_fn(|i| number(cells[i]).unwrap())))
        .collect();
    let whole: BTreeMap<_, _> = rows("whole")
        .filter_map(|(name, cells)| Some((name, [number(cells[0])?, number(cells[1])?])))
        .collect();
    let mut printed = rows("sulfur");
    let fine = ends(&printed.next().unwrap().1);
    let sulfur = printed.map(|(name, cells)| {
        // One crude is printed one column too far to the left.
        let late = usize::from(name == "Caspian H");
        let cell = |k: usize| k.checked_sub(late).and_then(|k| number(cells[k]));
        // The sulfur is cut more finely than the yield. An empty cell takes no part.
        let within = |[a, b]: [f64; 2]| {
            let (mut parts, mut sum) = (0.0, 0.0);
            for (k, &[c, d]) in fine.iter().enumerate() {
                if a <= c
                    && d <= b
                    && let Some(s) = cell(k)
                {
                    let part = if d.is_finite() { d - c } else { 1.0 };
                    parts += part;
                    sum += part * s;
                }
            }
            (parts > 0.0).then(|| sum / parts)
        };
        let mut found: Vec<_> = wide.iter().map(|c| within(*c)).collect();
        // None is printed for 360 to 380 °C. It is the mean of both neighbors.
        let gap = wide.iter().position(|c| *c == [360.0, 380.0]).unwrap();
        found[gap] = Some((found[gap - 1].unwrap() + found[gap + 1].unwrap()) / 2.0);
        let mass = cuts[name];
        // The table of one crude ends at 490 °C. The rest holds what the whole crude's sulfur leaves for it.
        let known: f64 = (0..CUTS).filter_map(|i| Some(found[i]? * mass[i])).sum();
        let open = |i: &usize| *i > 3 && found[*i].is_none();
        let rest: f64 = (0..CUTS).filter(open).map(|i| mass[i]).sum();
        assert_eq!(rest > 0.0, name == "Kuwait L", "{name}");
        let fill = (100.0 * whole[name][1] - known) / rest;
        // Below 130 °C there is next to none.
        let cell = |i: usize| found[i].unwrap_or(if i > 3 { fill } else { 0.0 });
        (name, std::array::from_fn(cell))
    });
    let sulfur = sulfur.collect();
    let ends = wide[..CUTS - 1].iter().map(|c| c[1]).collect();
    Crudes {
        ends,
        cuts,
        whole,
        sulfur,
    }
}

/// Crudes and what part each has in the blend.
type Blend = Vec<(&'static str, f64)>;

impl Crudes {
    fn alike(&self) -> Blend {
        let part = 1.0 / self.cuts.len() as f64;
        self.cuts.keys().map(|name| (*name, part)).collect()
    }

    /// The crudes that were measured from one place, in equal parts.
    fn from(&self, origin: &str) -> Result<Blend, Refusal> {
        let names: &[&'static str] = match origin {
            "west_africa" => &["Bonga", "Okwuib", "Aseng"],
            "north_africa" => &["El Sharara", "El Bouri", "Rhem."],
            "north_sea" => &["Forties"],
            "soviet_union" => &["Urals"],
            "middle_east" => &[
                "Arab L",
                "Arab M",
                "Arab H",
                "Basrah L",
                "Iranian H",
                "Kirkuk",
                "KEB",
                "Forouzan",
            ],
            "elsewhere" => return Ok(self.alike()),
            _ => return Err(Refusal::Origin(origin.to_string())),
        };
        let part = 1.0 / names.len() as f64;
        Ok(names.iter().map(|name| (*name, part)).collect())
    }

    fn mixed(&self, blend: &Blend) -> Result<Cuts, Refusal> {
        let sum: f64 = blend.iter().map(|(_, part)| part).sum();
        if (sum - 1.0).abs() > 1e-9 {
            return Err(Refusal::Shares(sum));
        }
        Ok(std::array::from_fn(|i| {
            let cut = |(name, part): &(&str, f64)| part * self.cuts[name][i];
            blend.iter().map(cut).sum()
        }))
    }

    /// wt% that has boiled up to a temperature. What the cuts lack counts as gas. Past the last measured border the last closed cut goes on.
    fn boiled(&self, cuts: &Cuts, t: f64) -> Result<f64, Refusal> {
        let (mut before, mut y) = (0.0, 100.0 - cuts.iter().sum::<f64>());
        if t < 0.0 {
            return Err(Refusal::Border(t));
        }
        for (i, &end) in self.ends.iter().enumerate() {
            let slope = cuts[i] / (end - before);
            let last = i + 1 == self.ends.len();
            if t <= end || last && t <= 2.0 * end - before {
                return Ok(y + slope * (t - before));
            }
            (before, y) = (end, y + cuts[i]);
        }
        Err(Refusal::Border(t))
    }

    fn groups(&self, cuts: &Cuts, borders: [f64; 4]) -> Result<[f64; 6], Refusal> {
        let mut y = [0.0; 4];
        for (y, t) in y.iter_mut().zip(borders) {
            *y = self.boiled(cuts, t)?;
        }
        let [a, b, c, d] = y;
        Ok([a, b - a, c - b, 100.0 - c, d - c, 100.0 - d])
    }

    /// wt% of the crude that is sulfur, in each group.
    fn groups_sulfur(&self, blend: &Blend) -> [f64; 6] {
        let cuts = self.mixed(blend).unwrap();
        let of = |i: usize| -> f64 {
            let s = |(name, part): &(&str, f64)| part * self.cuts[name][i] * self.sulfur[name][i];
            blend.iter().map(s).sum::<f64>() / 100.0
        };
        let whole: f64 = (0..CUTS).map(of).sum();
        let up_to = |t: f64| {
            let (mut before, mut s) = (0.0, 0.0);
            for (i, &end) in self.ends.iter().enumerate() {
                if t <= end {
                    return s + of(i) * (t - before) / (end - before);
                }
                (before, s) = (end, s + of(i));
            }
            // The open cut is parted by mass.
            let last = *self.ends.last().unwrap();
            let past = self.boiled(&cuts, t).unwrap() - self.boiled(&cuts, last).unwrap();
            s + of(CUTS - 1) * past / cuts[CUTS - 1]
        };
        let [a, b, c, d] = BORDERS.map(up_to);
        [a, b - a, c - b, whole - c, d - c, whole - d]
    }

    /// The crude of Taranto in 2005.
    fn slate(&self, soviet: Option<&[&'static str]>) -> Result<Blend, Refusal> {
        let kg = |q| plant::plant("refinery/taranto-2005", q);
        let [home, away] = ["national_crude", "imported_crude"].map(kg);
        let part = |origin| plant::plant("refinery/taranto", &format!("from_{origin}"));
        let origins = [
            "west_africa",
            "north_africa",
            "north_sea",
            "soviet_union",
            "middle_east",
            "elsewhere",
        ];
        // Italy's share is left out: the refinery's own account has it.
        let bought: f64 = origins.map(part).iter().sum();
        let mut blend = vec![("Val'Dagri", home / (home + away))];
        for origin in origins {
            let crudes = match soviet {
                Some(names) if origin == "soviet_union" => {
                    let part = 1.0 / names.len() as f64;
                    names.iter().map(|name| (*name, part)).collect()
                }
                _ => self.from(origin)?,
            };
            let weight = away / (home + away) * part(origin) / bought;
            blend.extend(crudes.iter().map(|(name, part)| (*name, part * weight)));
        }
        Ok(blend)
    }
}

/// wt% of the crude in each group, from a block diagram. The residue that was bought is taken out again.
fn shares(case: &str) -> [f64; 6] {
    let kt = |q| plant::plant(case, q);
    let vacuum = [kt("vacuum_gas_oil"), kt("vacuum_residue")];
    let own = vacuum[1] - kt("bought_residue");
    let groups = [
        kt("gas") + kt("naphtha"),
        kt("kerosene"),
        kt("gas_oil"),
        vacuum[0] + own,
        vacuum[0],
        own,
    ];
    groups.map(|g| 100.0 * g / kt("crude"))
}

fn second() -> BTreeMap<(&'static str, &'static str), f64> {
    let table = include_str!("../../../tests/fixtures/plant/refinery_year_reference.tsv");
    let row = |l: &'static str| {
        let cells: Vec<_> = l.split('\t').collect();
        ((cells[0], cells[1]), cells[2].parse().unwrap())
    };
    table.lines().skip(1).map(row).collect()
}

fn rms(a: &[f64], b: &[f64]) -> f64 {
    let sum: f64 = a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum();
    (sum / a.len() as f64).sqrt()
}

/// The rule of the bead: the root mean square miss in points, and those of both rivals.
fn level(law: f64, rivals: [f64; 2]) -> u8 {
    match law {
        _ if law <= 3.0 && rivals.iter().all(|r| law < *r) => 3,
        _ if law <= 5.0 => 2,
        _ => 1,
    }
}

#[test]
fn the_printed_accounts_close() {
    for (case, slack) in [
        ("refinery/taranto-2005", 0.05),
        ("refinery/taranto-plan", 0.11),
    ] {
        let kt = |q| plant::plant(case, q);
        let charge = kt("tower_charge");
        assert!((kt("crude") + kt("bought_residue") - charge).abs() < 0.05);
        let streams = [
            "gas",
            "naphtha",
            "kerosene",
            "gas_oil",
            "vacuum_gas_oil",
            "vacuum_residue",
        ];
        let out: f64 = streams.map(kt).iter().sum();
        assert!((out - charge).abs() < slack, "{case}: {out} of {charge}");
    }
    // The monthly account and the diagram print the same crude.
    let kg = |q| plant::plant("refinery/taranto-2005", q);
    assert_eq!(kg("imported_crude") + kg("national_crude"), kg("all_crude"));
    assert!((kg("all_crude") / 1e6 - kg("crude")).abs() < 0.05);
    // The plan is the year scaled up. It is no second plant.
    let [year, plan] = ["refinery/taranto-2005", "refinery/taranto-plan"].map(shares);
    assert!(year.iter().zip(plan).all(|(a, b)| (a - b).abs() < 0.42));
    println!("verdict plan_against_year {:.3}", rms(&year, &plan));

    // Falconara's crude tower took what its electricity says: the crude and the residue that was bought.
    let api = |q: &str| plant::plant("refinery/falconara-2004", q);
    let charge = api("crude_tower_electricity") / api("crude_tower_electricity_per_t");
    let fed = api("crude") + 1000.0 * api("bought_residue");
    assert!((charge / fed - 1.0).abs() < 1e-5, "{charge} {fed}");
    // The vacuum tower's heat fits its electricity with the figure of the fuel table, not with that of the energy table.
    let charge = api("vacuum_tower_electricity") / api("vacuum_tower_electricity_per_t");
    let by_heat = |table: &str| {
        let gwh = api(&format!("vacuum_tower_heat_in_the_{table}_table"));
        gwh * 3.6e6 / api("vacuum_tower_heat_per_t")
    };
    assert!((by_heat("fuel") / charge - 1.0).abs() < 0.002);
    assert!(by_heat("energy") / charge > 1.13);

    // The designer's streams add up to the charge that he names.
    for case in ["refinery/taranto-new-cpc", "refinery/taranto-new-urals"] {
        let sum: f64 = design(case).iter().sum();
        let charge = plant::plant(case, "charge") * 1000.0 / 24.0;
        assert!((sum / charge - 1.0).abs() < 0.006, "{case}: {sum} {charge}");
    }
}

/// t/h of the new unit: gas with light naphtha, then the others.
fn design(case: &str) -> Vec<f64> {
    let t_h = |q| plant::plant(case, q);
    let first = t_h("propane") + t_h("butane") + t_h("light_naphtha");
    let rest = NEW_UNIT.map(t_h);
    [first].into_iter().chain(rest).collect()
}

#[test]
fn a_blend_closes_and_a_higher_border_never_gives_less() {
    let crudes = crudes();
    assert_eq!((crudes.cuts.len(), crudes.sulfur.len()), (37, 37));
    let mut blends = vec![crudes.slate(None).unwrap(), crudes.alike()];
    blends.extend(crudes.cuts.keys().map(|name| vec![(*name, 1.0)]));
    for blend in &blends {
        let cuts = crudes.mixed(blend).unwrap();
        let [a, b, c, rest, d, e] = crudes.groups(&cuts, BORDERS).unwrap();
        assert!((a + b + c + rest - 100.0).abs() < 1e-9 && (d + e - rest).abs() < 1e-9);
        let steps = (0..=122).map(|i| crudes.boiled(&cuts, 5.0 * f64::from(i)).unwrap());
        let steps: Vec<_> = steps.collect();
        assert!(steps.windows(2).all(|w| w[0] <= w[1]));
        // The cuts lack a percent at most.
        assert!((-1e-9..1.01).contains(&steps[0]), "{}", steps[0]);
    }
    // The cuts of the crude hold its sulfur within 7%.
    let slate = crudes.slate(None).unwrap();
    let [a, b, c, rest, ..] = crudes.groups_sulfur(&slate);
    let whole: f64 = slate.iter().map(|(n, p)| p * crudes.whole[n][1]).sum();
    assert!(((a + b + c + rest) / whole - 1.0).abs() < 0.07);

    // Refused: parts that do not add up, a border that nobody measured, a place that no crude comes from.
    let half = vec![("Urals", 0.5)];
    assert_eq!(crudes.mixed(&half), Err(Refusal::Shares(0.5)));
    let urals = crudes.cuts["Urals"];
    for t in [-1.0, 611.0] {
        assert_eq!(crudes.boiled(&urals, t), Err(Refusal::Border(t)));
    }
    let nowhere = Refusal::Origin("south_america".to_string());
    assert_eq!(crudes.from("south_america"), Err(nowhere));
}

#[test]
fn the_year_of_taranto_is_not_foretold() {
    let crudes = crudes();
    let slate = crudes.mixed(&crudes.slate(None).unwrap()).unwrap();
    let soviet = crudes.slate(Some(&SOVIET)).unwrap();
    let ways = [
        ("law", slate, 0.0),
        ("alike", crudes.mixed(&crudes.alike()).unwrap(), 0.0),
        ("lower", slate, -10.0),
        ("higher", slate, 10.0),
        ("soviet", crudes.mixed(&soviet).unwrap(), 0.0),
    ];
    let mut made: BTreeMap<_, _> = ways
        .iter()
        .map(|(way, cuts, by)| (*way, crudes.groups(cuts, BORDERS.map(|t| t + by)).unwrap()))
        .collect();
    made.insert("habit", HABIT);
    made.insert("sulfur", crudes.groups_sulfur(&crudes.slate(None).unwrap()));
    let theirs = second();
    for (way, values) in &made {
        for (group, value) in GROUPS.iter().zip(values) {
            let other = theirs[&("taranto-2005", format!("{way}:{group}").as_str())];
            assert!(
                (value - other).abs() < 1e-8,
                "{way} {group}: {value} {other}"
            );
        }
    }
    for (value, posted) in made["law"].iter().zip(POSTED) {
        assert!((value - posted).abs() < 0.0051, "{value} {posted}");
    }

    let plant = shares("refinery/taranto-2005");
    for (i, group) in GROUPS.iter().enumerate() {
        let [law, alike, habit] = ["law", "alike", "habit"].map(|way| made[way][i]);
        let other = theirs[&("taranto-2005", format!("law:{group}").as_str())];
        println!(
            "number taranto-2005 {group} {:.4} {law:.4} {alike:.4} {habit:.4} {other:.4}",
            plant[i]
        );
    }
    let miss = |way| rms(&made[way], &plant);
    for way in ["law", "alike", "habit", "lower", "higher", "soviet"] {
        println!("verdict taranto-2005:{way} {:.3}", miss(way));
    }
    let [law, alike, habit] = ["law", "alike", "habit"].map(miss);
    // Level 1, and worse than either rival. No variant changes that.
    assert_eq!(level(law, [alike, habit]), 1);
    assert!(law > alike && law > habit);
    assert!(
        ["lower", "higher", "soviet"]
            .iter()
            .all(|way| miss(way) > alike)
    );
    assert!(
        (law - 13.62).abs() < 0.01 && (alike - 11.73).abs() < 0.01 && (habit - 12.44).abs() < 0.01
    );

    // What the refinery recovered beside what the crude brought. The bought residue brought more, and nobody prints how much.
    let sulfur: f64 = made["sulfur"][..4].iter().sum();
    let kt = |q| plant::plant("refinery/taranto-2005", q);
    let crude = sulfur / 100.0 * kt("crude");
    println!(
        "verdict sulfur_recovered_over_crude {:.3}",
        kt("sulfur") / crude
    );
}

#[test]
fn the_rule_knows_three_outcomes() {
    assert_eq!(level(2.9, [3.1, 4.0]), 3);
    assert_eq!(level(2.9, [2.8, 4.0]), 2);
    assert_eq!(level(4.9, [9.0, 9.0]), 2);
    assert_eq!(level(5.1, [9.0, 9.0]), 1);
}

#[test]
fn three_other_refineries_and_a_designer_are_reported() {
    let crudes = crudes();
    let theirs = second();
    let alike = crudes.mixed(&crudes.alike()).unwrap();
    let alike_left = crudes.groups(&alike, BORDERS).unwrap()[3];
    let line = |case: &str, quantity: &str, plant: f64, law: f64, second: f64| {
        println!("number {case} {quantity} {plant:.4} {law:.4} {alike_left:.4} nan {second:.4}");
    };

    // Falconara: its vacuum tower took the residue, the bought one included.
    let api = |q: &str| plant::plant("refinery/falconara-2004", q);
    let tower = api("vacuum_tower_electricity") / api("vacuum_tower_electricity_per_t");
    let left = 100.0 * (tower - 1000.0 * api("bought_residue")) / api("crude");
    let other = theirs[&("taranto-2005", "alike:atmospheric_residue")];
    line(
        "falconara-2004",
        "atmospheric_residue",
        left,
        alike_left,
        other,
    );
    assert!((alike_left - left - 4.28).abs() < 0.02, "{left}");

    // Rome: the visbreaker took residue, and the vacuum tower by turns residue and what the visbreaker left. That leaves a range.
    let rome = |q| plant::plant("refinery/rome-2004", q);
    let least = 100.0 * rome("visbreaker_charge") / rome("crude");
    let most = least + 1e5 * rome("vacuum_tower_charge") / rome("crude");
    println!("verdict rome_least {least:.2}");
    println!("verdict rome_most {most:.2}");
    assert!(least < alike_left && alike_left < most && most - least > 11.0);

    // Sarroch, seen before the forecast was made: a straight line through the 37 crudes, by density.
    let saras = |q: &str| plant::plant("refinery/sarroch-2003", q);
    let towers = ["t1", "t2", "rt2"];
    let charge: f64 = towers
        .iter()
        .flat_map(|t| (1..=4).map(move |i| format!("{t}_charge_{i}")))
        .map(|q| saras(&q))
        .sum();
    let residue = ["residue_to_v1", "residue_to_v2", "residue_to_cracker"].map(saras);
    let left = 100.0 * residue.iter().sum::<f64>() / charge;
    let points: Vec<[f64; 2]> = crudes
        .cuts
        .iter()
        .map(|(name, cuts)| {
            [
                crudes.whole[name][0],
                crudes.groups(cuts, BORDERS).unwrap()[3],
            ]
        })
        .collect();
    let mean = |i: usize| points.iter().map(|p| p[i]).sum::<f64>() / points.len() as f64;
    let [x, y] = [mean(0), mean(1)];
    let over: f64 = points.iter().map(|p| (p[0] - x) * (p[1] - y)).sum();
    let slope = over / points.iter().map(|p| (p[0] - x).powi(2)).sum::<f64>();
    // Water weighs 0.999019 g/cm³ at 60 °F.
    let density = 141.5 / (131.5 + saras("crude_gravity_of_2005")) * 0.999019;
    let law = y + slope * (density - x);
    let other = theirs[&("sarroch-2003", "by_density:atmospheric_residue")];
    assert!((law - other).abs() < 1e-7, "{law} {other}");
    line("sarroch-2003", "atmospheric_residue", left, law, other);

    // The new unit's designer prints his cuts, and there the measured crudes come within three points of him.
    for (case, assays, misses) in [
        ("taranto-new-cpc", &["CPC1", "CPC2"][..], &[1.24, 1.26][..]),
        ("taranto-new-urals", &["Urals"], &[2.74]),
    ] {
        let key = format!("refinery/{case}");
        let flows = design(&key);
        let sum: f64 = flows.iter().sum();
        let plant: Vec<_> = flows.iter().map(|f| 100.0 * f / sum).collect();
        let at = NEW_UNIT.map(|c| plant::plant(&key, &format!("{c}_from")));
        let parted = |cuts: &Cuts| {
            let y = at.map(|t| crudes.boiled(cuts, t).unwrap());
            let from = [0.0].into_iter().chain(y);
            let to = y.into_iter().chain([100.0]);
            to.zip(from).map(|(b, a)| b - a).collect::<Vec<_>>()
        };
        let same = parted(&alike);
        for (assay, miss) in assays.iter().zip(misses) {
            let made = parted(&crudes.cuts[assay]);
            let names = ["light_naphtha"].into_iter().chain(NEW_UNIT);
            for (i, name) in names.enumerate() {
                let other = theirs[&(case, format!("{assay}:{name}").as_str())];
                assert!((made[i] - other).abs() < 1e-8, "{assay} {name}");
                println!(
                    "number {case}:{assay} {name} {:.4} {:.4} {:.4} nan {other:.4}",
                    plant[i], made[i], same[i]
                );
            }
            println!("verdict {case}:{assay} {:.3}", rms(&made, &plant));
            println!("verdict {case}:{assay}:alike {:.3}", rms(&same, &plant));
            assert!((rms(&made, &plant) - miss).abs() < 0.01);
            // For Urals the mean of all crudes comes closer than the crude itself.
            let own_is_closer = rms(&made, &plant) < rms(&same, &plant);
            assert_eq!(own_is_closer, *assay != "Urals");
        }
    }
}
