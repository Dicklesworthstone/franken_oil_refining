//! The family of planning problems (§61.2). One case is a plan of ten periods for one refinery on one day's prices,
//! availabilities and outages.
//!
//! Every number is an integer: a volume in barrels, a coefficient in ten-thousandths, a price in cents a barrel. So a case has
//! one text, and its digest is the same on every machine. `family.py` makes the same text from its own code.

use std::collections::BTreeMap;
use std::fmt::Write as _;

pub const PERIODS: usize = 10;
pub const ROWS: usize = 500;
pub const COLS: usize = 1500;
/// A coefficient of one.
pub const ONE: i32 = 10_000;
/// Case `n` starts from the seed `SEED + n`.
pub const SEED: u64 = 20_260_906;

const POOLS: [&str; 22] = [
    "c4", "lsr", "hn", "kero", "dies", "vgo", "vr", "ref", "iso", "alk", "catg", "lco", "slurry",
    "olef", "hcn", "hcd", "ckn", "ckgo", "htk", "htd", "h2", "fg",
];
/// Each unit with what it takes in one period, in thousands of barrels.
const UNITS: [(&str, i64); 10] = [
    ("cdu", 2000),
    ("vdu", 1100),
    ("crf", 420),
    ("fcc", 640),
    ("hcu", 330),
    ("coker", 300),
    ("kht", 260),
    ("dht", 560),
    ("alky", 90),
    ("isom", 130),
];
/// Each product with its price in thousandths of the marker's, and its demand in one period in thousands of barrels.
const PRODUCTS: [(&str, i64, i64); 6] = [
    ("reg", 1190, 520),
    ("prem", 1290, 160),
    ("jet", 1180, 260),
    ("ulsd", 1240, 640),
    ("fuel", 760, 140),
    ("lpg", 520, 110),
];
const QUALITIES: [&str; 12] = [
    "reg_ron",
    "reg_rvp",
    "reg_s",
    "prem_ron",
    "prem_rvp",
    "prem_s",
    "jet_s",
    "jet_smoke",
    "ulsd_s",
    "ulsd_cet",
    "fuel_s",
    "fuel_visc",
];
const IN_A_PERIOD: usize = POOLS.len() + UNITS.len() + PRODUCTS.len() + QUALITIES.len();
/// The kinds of rows, with how many of each there are.
pub const ROW_FAMILIES: [(&str, usize); 4] = [
    ("material balance", PERIODS * POOLS.len()),
    ("unit capacity", PERIODS * UNITS.len()),
    ("product balance", PERIODS * PRODUCTS.len()),
    ("blend quality", PERIODS * QUALITIES.len()),
];

const CUTS: [&str; 7] = ["c4", "lsr", "hn", "kero", "dies", "vgo", "vr"];
/// In its second mode a crude unit cuts deeper into diesel.
const SHIFT: [i64; 7] = [0, 0, -90, -140, 330, -100, 0];
/// What each crude holds of the cuts, and its price against the marker in cents.
const CRUDES: [([i64; 7], i64); 16] = [
    ([180, 720, 1640, 1380, 2440, 2560, 960], 310),
    ([150, 650, 1580, 1420, 2510, 2650, 910], 260),
    ([210, 880, 1850, 1460, 2280, 2230, 960], 420),
    ([120, 540, 1320, 1240, 2300, 2840, 1530], -80),
    ([110, 500, 1260, 1180, 2220, 2930, 1690], -190),
    ([90, 430, 1100, 1090, 2130, 3010, 2030], -420),
    ([70, 360, 940, 980, 1990, 3090, 2450], -760),
    ([60, 310, 850, 910, 1880, 3120, 2750], -990),
    ([40, 210, 620, 760, 1700, 3200, 3350], -1480),
    ([30, 160, 520, 690, 1620, 3240, 3610], -1720),
    ([260, 1050, 2060, 1520, 2180, 1960, 730], 560),
    ([170, 690, 1600, 1500, 2620, 2510, 810], 330),
    ([100, 470, 1190, 1150, 2260, 2960, 1770], -260),
    ([130, 590, 1420, 1300, 2410, 2760, 1290], 40),
    ([80, 390, 1010, 1030, 2060, 3050, 2280], -590),
    ([240, 960, 1950, 1490, 2230, 2090, 850], 500),
];
/// Octane, vapor pressure and sulfur of each gasoline component.
const GASOLINE: [(&str, [i64; 3]); 8] = [
    ("c4", [930, 520, 0]),
    ("lsr", [690, 120, 90]),
    ("ref", [965, 40, 1]),
    ("iso", [870, 130, 1]),
    ("alk", [950, 50, 5]),
    ("catg", [925, 70, 45]),
    ("hcn", [760, 60, 2]),
    ("ckn", [660, 90, 400]),
];
/// What can be bought, in thousandths of the marker's price.
const BUYS: [(&str, i64); 8] = [
    ("vgo", 1040),
    ("c4", 560),
    ("ref", 1310),
    ("htd", 1230),
    ("h2", 330),
    ("vr", 640),
    ("kero", 1090),
    ("olef", 610),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// Cents a barrel.
    pub cost: i64,
    /// Barrels; none if nothing limits it.
    pub most: Option<i64>,
    /// Rows and coefficients, by row.
    pub parts: Vec<(usize, i64)>,
}

/// Minimise the cost over columns from zero up to their limits, with every row between its two limits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Case {
    pub number: u64,
    pub columns: Vec<Column>,
    /// Barrels times [`ONE`].
    pub rows: Vec<(Option<i64>, Option<i64>)>,
}

/// `SplitMix64`.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: i64) -> i64 {
        (self.next() % n.unsigned_abs()).cast_signed()
    }

    /// `base`, which is not negative, moved by at most so many thousandths and rounded down.
    fn about(&mut self, base: i64, permille: i64) -> i64 {
        base * (1000 - permille + self.below(2 * permille + 1)) / 1000
    }
}

/// The number of a row within its period.
fn row(name: &str) -> usize {
    let units = UNITS.iter().map(|(unit, _)| unit);
    let products = PRODUCTS.iter().map(|(product, ..)| product);
    let mut all = POOLS.iter().chain(units).chain(products).chain(&QUALITIES);
    all.position(|n| *n == name).expect("a row of the family")
}

type Parts = Vec<(&'static str, i64)>;

/// Every way to run a unit: the unit, its feed, and what a barrel of the feed becomes.
fn runs() -> Vec<(&'static str, &'static str, Parts)> {
    let mut all = Vec::new();
    for (feed, loss) in [("hn", 0), ("hcn", 60), ("ckn", 220)] {
        for s in 0..3 {
            let made = vec![
                ("ref", 8620 - 260 * s - loss),
                ("h2", 780 + 90 * s),
                ("c4", 380 + 110 * s),
                ("fg", 420 + 80 * s),
            ];
            all.push(("crf", feed, made));
        }
    }
    for (feed, poor) in [("vgo", 0), ("ckgo", 420), ("vr", 1500)] {
        for s in 0..3 {
            let made = vec![
                ("catg", 4700 + 330 * s - poor),
                ("lco", 2380 - 370 * s + poor / 3),
                ("slurry", 960 - 190 * s + poor / 2),
                ("olef", 1390 + 210 * s - poor / 4),
                ("c4", 280 + 40 * s),
                ("fg", 520 + 60 * s),
            ];
            all.push(("fcc", feed, made));
        }
    }
    for (feed, hard) in [("vgo", 0), ("lco", 260), ("ckgo", 390)] {
        for s in 0..2 {
            let made = vec![
                ("hcn", 2650 + 900 * s),
                ("hcd", 7300 - 1050 * s),
                ("c4", 340 + 130 * s),
                ("fg", 260 + 90 * s),
                ("h2", -(1650 + 260 * s + hard)),
            ];
            all.push(("hcu", feed, made));
        }
    }
    for feed in ["vr", "slurry"] {
        for s in 0..2 {
            let made = vec![
                ("ckn", 1480 + 140 * s),
                ("ckgo", 4720 - 310 * s),
                ("olef", 410 + 60 * s),
                ("fg", 880 + 110 * s),
            ];
            all.push(("coker", feed, made));
        }
    }
    for s in 0..2 {
        let made = vec![
            ("htk", 9930 - 30 * s),
            ("h2", -(170 + 110 * s)),
            ("fg", 40 + 20 * s),
        ];
        all.push(("kht", "kero", made));
    }
    for (feed, hard) in [("dies", 0), ("lco", 480), ("ckgo", 610)] {
        for s in 0..2 {
            let made = vec![
                ("htd", 9890 - 60 * s),
                ("h2", -(330 + 210 * s + hard)),
                ("fg", 70 + 30 * s),
            ];
            all.push(("dht", feed, made));
        }
    }
    for s in 0..2 {
        let made = vec![("alk", 17300 - 900 * s), ("c4", -(6900 - 700 * s))];
        all.push(("alky", "olef", made));
        let made = vec![
            ("iso", 9760 - 180 * s),
            ("h2", -(40 + 30 * s)),
            ("fg", 160 + 60 * s),
        ];
        all.push(("isom", "lsr", made));
    }
    all
}

/// Every way into a product: the product, a component, and by how much a barrel of it is better than each limit.
fn blends() -> Vec<(&'static str, &'static str, Parts)> {
    let mut all = Vec::new();
    for (product, limits, octane, vapor) in [
        ("reg", ["reg_ron", "reg_rvp", "reg_s"], 910, 90),
        ("prem", ["prem_ron", "prem_rvp", "prem_s"], 950, 85),
    ] {
        for (part, [o, v, s]) in GASOLINE {
            let better = [(o - octane) * 1000, (vapor - v) * 1000, (10 - s) * 1000];
            all.push((product, part, limits.into_iter().zip(better).collect()));
        }
    }
    for (part, s, smoke) in [("kero", 900, 22), ("htk", 5, 23), ("hcd", 2, 27)] {
        let better = vec![
            ("jet_s", (300 - s) * 100),
            ("jet_smoke", (smoke - 21) * 10_000),
        ];
        all.push(("jet", part, better));
    }
    for (part, s, cetane) in [
        ("htd", 8, 49),
        ("htk", 5, 45),
        ("hcd", 2, 58),
        ("kero", 900, 44),
        ("lco", 700, 22),
    ] {
        let better = vec![
            ("ulsd_s", (12 - s) * 1000),
            ("ulsd_cet", (cetane - 46) * 10_000),
        ];
        all.push(("ulsd", part, better));
    }
    for (part, s, thick) in [
        ("vr", 310, 600),
        ("slurry", 180, 330),
        ("lco", 60, 120),
        ("vgo", 160, 280),
        ("ckgo", 190, 260),
        ("dies", 70, 90),
    ] {
        let better = vec![
            ("fuel_s", (250 - s) * 100),
            ("fuel_visc", (380 - thick) * 100),
        ];
        all.push(("fuel", part, better));
    }
    all.push(("lpg", "c4", Vec::new()));
    all.push(("lpg", "olef", Vec::new()));
    all
}

/// What one day brings: prices in cents, and what can be had.
struct Day {
    marker: i64,
    crudes: Vec<(i64, i64)>,
    products: [i64; 6],
    buys: [i64; 8],
    /// One unit in four is down in one period, by so many thousandths.
    lost: [Option<(usize, i64)>; 10],
}

impl Day {
    fn new(rng: &mut Rng) -> Self {
        let marker = rng.about(7400, 180);
        let prices = CRUDES.map(|(_, off)| rng.about((marker + off).max(100), 25));
        let had = CRUDES.map(|_| {
            if rng.below(8) == 0 {
                0
            } else {
                rng.about(420_000, 450)
            }
        });
        Self {
            marker,
            crudes: prices.into_iter().zip(had).collect(),
            products: PRODUCTS.map(|(_, share, _)| rng.about(marker * share / 1000, 90)),
            buys: BUYS.map(|(_, share)| rng.about(marker * share / 1000, 40)),
            lost: UNITS.map(|_| {
                (rng.below(4) == 0).then(|| {
                    let when = rng.next() % PERIODS as u64;
                    (when as usize, 300 + rng.below(500))
                })
            }),
        }
    }
}

impl Case {
    #[must_use]
    pub fn new(number: u64) -> Self {
        let mut rng = Rng(SEED + number);
        let day = Day::new(&mut rng);
        let (runs, blends) = (runs(), blends());
        let mut case = Self {
            number,
            columns: Vec::with_capacity(COLS),
            rows: Vec::with_capacity(ROWS),
        };
        // What comes later is worth a little less.
        let mut later = 1000;
        for period in 0..PERIODS {
            case.crudes(period, later, &day);
            case.units_and_blends(period, &runs, &blends);
            case.stocks(period, day.marker);
            case.market(period, later, &day, &mut rng);
            case.limits(period, &day, &mut rng);
            later -= 3;
        }
        assert_eq!((case.rows.len(), case.columns.len()), (ROWS, COLS));
        case
    }

    /// A column from zero to `most`, with its coefficients by the names of the rows of its period.
    fn add(&mut self, period: usize, cost: i64, most: Option<i64>, parts: &[(&str, i64)]) {
        let mut by_row = BTreeMap::new();
        for (name, part) in parts {
            let taken = by_row.insert(period * IN_A_PERIOD + row(name), *part);
            assert!(taken.is_none(), "{name} twice in one column");
        }
        let parts = by_row.into_iter().collect();
        self.columns.push(Column { cost, most, parts });
    }

    fn crudes(&mut self, period: usize, later: i64, day: &Day) {
        for ((shares, _), (price, had)) in CRUDES.iter().zip(&day.crudes) {
            for mode in 0..2 {
                let cuts = CUTS.iter().zip(shares).zip(SHIFT);
                let mut parts: Parts = cuts
                    .map(|((cut, share), shift)| (*cut, share + mode * shift))
                    .collect();
                let heavy = parts[5].1 + parts[6].1;
                parts.extend([("fg", 120), ("cdu", ONE.into()), ("vdu", heavy)]);
                let cost = price * later / 1000 + 45 + 6 * mode;
                self.add(period, cost, Some(*had), &parts);
            }
        }
    }

    fn units_and_blends(
        &mut self,
        period: usize,
        runs: &[(&'static str, &'static str, Parts)],
        blends: &[(&'static str, &'static str, Parts)],
    ) {
        let one = i64::from(ONE);
        for (unit, feed, made) in runs {
            let mut parts = vec![(*feed, -one), (*unit, one)];
            parts.extend(made);
            let place = UNITS.iter().position(|(name, _)| name == unit);
            let place = i64::try_from(place.expect("a unit")).expect("a small number");
            self.add(period, 25 + 7 * place, None, &parts);
        }
        for (product, part, better) in blends {
            let mut parts = vec![(*part, -one), (*product, one)];
            parts.extend(better.iter().filter(|(_, much)| *much != 0));
            self.add(period, 3, None, &parts);
        }
    }

    /// What is kept from one period to the next. After the last one, stock is worth six tenths of the marker.
    fn stocks(&mut self, period: usize, marker: i64) {
        let one = i64::from(ONE);
        let pools = POOLS.iter().filter(|name| !burnt(name));
        let pools = pools.map(|name| (*name, 120_000));
        let products = PRODUCTS.iter().map(|(name, ..)| (*name, 200_000));
        let last = period + 1 == PERIODS;
        for (name, most) in pools.chain(products) {
            let cost = if last { -(marker * 6 / 10) } else { 4 };
            self.add(period, cost, Some(most), &[(name, -one)]);
            if !last {
                let next = (period + 1) * IN_A_PERIOD + row(name);
                let column = self.columns.last_mut().expect("it was just added");
                column.parts.push((next, one));
            }
        }
    }

    /// Sales under contract and beyond it, and purchases.
    fn market(&mut self, period: usize, later: i64, day: &Day, rng: &mut Rng) {
        let one = i64::from(ONE);
        for ((name, _, demand), price) in PRODUCTS.iter().zip(day.products) {
            let price = price * later / 1000;
            let demand = rng.about(demand * 1000, 200);
            self.add(period, -price, Some(demand), &[(name, -one)]);
            let beyond = -(price * 93 / 100);
            self.add(period, beyond, Some(demand / 2), &[(name, -one)]);
        }
        for ((name, _), price) in BUYS.iter().zip(day.buys) {
            self.add(period, price * later / 1000, Some(60_000), &[(name, one)]);
        }
    }

    fn limits(&mut self, period: usize, day: &Day, rng: &mut Rng) {
        let one = i64::from(ONE);
        let mut opening = |stock, permille| {
            let stock = if period == 0 {
                rng.about(stock, permille)
            } else {
                0
            };
            Some(-stock * one)
        };
        for name in POOLS {
            // Hydrogen and fuel gas may be burnt, and nothing else is thrown away.
            self.rows.push(if burnt(name) {
                (Some(0), None)
            } else {
                let stock = opening(40_000, 500);
                (stock, stock)
            });
        }
        for ((_, capacity), lost) in UNITS.iter().zip(day.lost) {
            let most = capacity * 1000;
            let most = match lost {
                Some((when, part)) if when == period => most * (1000 - part) / 1000,
                _ => most,
            };
            self.rows.push((None, Some(most * one)));
        }
        for _ in PRODUCTS {
            let stock = opening(60_000, 400);
            self.rows.push((stock, stock));
        }
        self.rows.extend([(Some(0), None); QUALITIES.len()]);
    }

    /// The case as its digest sees it.
    #[must_use]
    pub fn text(&self) -> String {
        let say = |value: Option<i64>| value.map_or("-".to_string(), |v| v.to_string());
        let mut out = format!("case {}\n", self.number);
        for column in &self.columns {
            let _ = write!(out, "c {} {}", column.cost, say(column.most));
            for (row, part) in &column.parts {
                let _ = write!(out, " {row}:{part}");
            }
            out.push('\n');
        }
        for (low, high) in &self.rows {
            let _ = writeln!(out, "r {} {}", say(*low), say(*high));
        }
        out
    }

    #[must_use]
    pub fn digest(&self) -> String {
        blake3::hash(self.text().as_bytes()).to_hex().to_string()
    }

    /// How many coefficients there are, and the smallest and the largest without their signs.
    #[must_use]
    pub fn coefficients(&self) -> (usize, i64, i64) {
        let parts = self.columns.iter().flat_map(|c| &c.parts);
        let sizes: Vec<i64> = parts.map(|(_, part)| part.abs()).collect();
        let (least, most) = (sizes.iter().min(), sizes.iter().max());
        (sizes.len(), *least.unwrap_or(&0), *most.unwrap_or(&0))
    }
}

fn burnt(name: &str) -> bool {
    ["h2", "fg"].contains(&name)
}
