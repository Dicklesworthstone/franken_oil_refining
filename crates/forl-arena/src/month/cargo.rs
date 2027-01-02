//! A cargo of Merey is not what its papers say. How far that moves what it is worth, and how often the range that says so holds (RC-47).
//!
//! The refinery runs on the cargo as it is: a mixture of its own crude and the cargo goes through every unit, at the settings of the month's menu. The plan
//! is the best that knows the cargo's true cuts.

use super::crude::{
    PARTS, Parcel, Planned, Unpriced, Way, Weeks, bid, card, finest, list, micro_bbl, told,
};
use super::hours::{Setting, Works};
use super::managers::MENU;
use super::outside::quoted;
use super::plant::{CRUDE, DAYS, Dice, Outside, STOCKS};
use super::rins;
use super::site::crudes::{self, Assay, Cut};
use forl_rulebook::rfs::cheapest;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

/// Shares of Merey that the planner may choose from, in thousandths of the oil's weight. What lies between two of them it gets by running both in turn.
/// With 150 every setting of the menu is known, with 300 only four of them.
pub const SHARES: [u16; 3] = [0, 150, 300];
/// The year whose fuel law the gasoline owes.
const YEAR: u64 = 2026;

/// Where the cuts of a study of mixed crudes end, °C (Processes 2023, 11, 1879). Another laboratory gave finer ones for three crudes of the same names, Urals,
/// Arab Medium and Basrah Heavy (Energies 2022, 15, 7765). A cut of another assay belongs where its middle lies: Merey's change over at 100, 200, 250, 343 and
/// 550 °C.
const ENDS_C: [f64; 5] = [100.0, 180.0, 240.0, 360.0, 540.0];
/// How a cargo can miss its papers: in each of those six cuts, and in its sulfur.
pub const MISSES: usize = ENDS_C.len() + 2;
/// The root mean square of the logarithms by which the eighteen pairs of cuts differ is 0.094. Three crudes are few, and one cut of Urals makes a third of
/// the squares. Nobody has compared the sulfur, so it gets the same.
pub const SPREAD: f64 = 0.094;
/// A range that should hold 90 in 100 cargos reaches so many times their spread to each side. For a normal distribution that is 1.645, and with it the range
/// held only 168 of the 200 cargos of a first trial: some cargos lose several settings at once, and that is no straight line. This is the 181st smallest of
/// the 200 distances in that trial (split conformal prediction). A second trial with other cargos judges it.
const NINETY: f64 = 1.871;
/// The parcels of the trial land on one of so many days, from 0, and would last the refinery between so many hours. Only for such a parcel is there a
/// range: a later or larger one needs every hour with much of it, and FORL refuses those hours for some cargos.
const TRIED_DAYS: usize = 12;
const TRIED_HOURS: [usize; 2] = [40, 60];
const THREADS: usize = 8;

/// The ways that the refinery can run with some shares of another crude, and those that it refuses, each with its reason.
#[derive(Clone, Debug, Default)]
pub struct Mixed {
    pub ways: Vec<Way>,
    pub refused: Vec<(String, String)>,
}

impl Mixed {
    /// Is there a way to run any of the other crude? If not, this says why.
    pub fn runs(&self) -> Result<(), String> {
        if self.ways.iter().any(|way| way.heavy > 0) {
            return Ok(());
        }
        let why = self.refused.iter();
        let why = why.map(|(name, why)| format!("{name}: {why}"));
        Err(why.collect::<Vec<_>>().join("; "))
    }
}

/// Settle every setting of the menu for each share of another crude, in thousandths of the oil's weight. Nothing of it is the refinery as it stands.
pub fn mixed(works: &Works, other: &Assay, shares: &[u16], menu: &[Setting]) -> Mixed {
    let mut all = Mixed::default();
    for &heavy in shares {
        let blended;
        let works = match heavy {
            0 => works,
            _ => match blend(works, other, heavy) {
                Ok(found) => {
                    blended = found;
                    &blended
                }
                Err(why) => {
                    all.refused.push((format!("{heavy}"), why));
                    continue;
                }
            },
        };
        for &setting in menu {
            match works.at(setting) {
                Ok(hour) => all.ways.push(Way::of(works, &hour, heavy)),
                Err(why) => {
                    let name = format!("{heavy}-{setting}");
                    all.refused.push((name, why.to_string()));
                }
            }
        }
    }
    all
}

/// The refinery on a mixture of its own crude and another one.
fn blend(works: &Works, other: &Assay, heavy: u16) -> Result<Works, String> {
    let share = f64::from(heavy) / 1000.0;
    let parts = [(&**crudes::leona(), 1.0 - share), (other, share)];
    let name = format!("leona-{}{heavy}", other.name());
    let crude = Assay::mixed(name, &parts).map_err(|why| why.to_string())?;
    works.with_crude(Arc::new(crude))
}

/// The same for each of them, on [`THREADS`] threads. The answers come in the order of the questions.
fn at_once<T: Sync, R: Send>(items: &[T], answer: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(i) else {
                return done;
            };
            done.push((i, answer(item)));
        }
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..THREADS).map(|_| scope.spawn(work)).collect();
        let done = threads
            .into_iter()
            .flat_map(|one| one.join().expect("a worker"));
        let mut done: Vec<_> = done.collect();
        done.sort_by_key(|(i, _)| *i);
        done.into_iter().map(|(_, found)| found).collect()
    })
}

/// What a cargo holds whose papers say `paper`. Each cut weighs so many times as much as its papers say, by the logarithm of it, before all of them are
/// brought back to the whole. The last miss is the sulfur's. Weight and volume of a cargo are measured, so the density stays the papers'.
pub fn cargo(paper: &Assay, misses: [f64; MISSES]) -> Result<Assay, String> {
    let factor = |cut: &Cut| {
        let middle = (cut.from_c + cut.to_c) / 2.0;
        misses[ENDS_C.partition_point(|end| *end <= middle)].exp()
    };
    let all: f64 = paper
        .cuts()
        .iter()
        .map(|cut| cut.weight * factor(cut))
        .sum();
    let scale = 100.0 / all;
    let cuts = paper.cuts().iter().map(|cut| {
        let mut other = *cut;
        other.weight *= factor(cut) * scale;
        other.holds[1] *= misses[MISSES - 1].exp();
        other
    });
    let last = paper.cuts().len() - 1;
    let mut share = 0.0;
    let mut curve = vec![paper.curve()[0]];
    for two in paper.curve().windows(2) {
        let middle = (two[0][0] + two[1][0]) / 2.0;
        let cut = paper.cuts().partition_point(|cut| cut.to_c <= middle);
        share += (two[1][1] - two[0][1]) * factor(&paper.cuts()[cut.min(last)]) * scale;
        curve.push([two[1][0], f64::min(share, 1.0)]);
    }
    let name = format!("{}-cargo", paper.name());
    Assay::new(name, paper.gravity(), cuts.collect(), curve).map_err(|why| why.to_string())
}

/// The cargo that is as its papers say, and behind it two for each miss, one spread to each side.
pub fn sides() -> Vec<[f64; MISSES]> {
    let mut sides = vec![[0.0; MISSES]];
    for miss in 0..MISSES {
        for side in [SPREAD, -SPREAD] {
            sides.push(std::array::from_fn(|i| if i == miss { side } else { 0.0 }));
        }
    }
    sides
}

/// Where 90 in 100 cargos should lie, from what each of [`sides`] is worth. Every miss counts for itself and in a straight line, and the middle moves with the
/// mean of its two sides.
pub fn range(worths: &[f64]) -> [f64; 2] {
    let paper = worths[0];
    let (mut middle, mut square) = (paper, 0.0);
    for two in worths[1..].chunks(2) {
        middle += (two[0] + two[1]) / 2.0 - paper;
        square += ((two[0] - two[1]) / 2.0).powi(2);
    }
    let half = NINETY * f64::sqrt(square);
    [middle - half, middle + half]
}

/// A month as a buyer of Merey sees it, and the parcel that is on offer.
struct Offered {
    /// At the prices as they are printed, and where every ton of gasoline pays for its certificates.
    printed: Weeks,
    decides: Weeks,
    /// Cents for a ton of gasoline.
    owes: i128,
    parcel: Parcel,
    micro_bbl: i128,
    /// The plan without the parcel for each of [`PARTS`], made when somebody asks for it.
    without: [OnceLock<Result<Planned, Unpriced>>; PARTS.len()],
}

impl Offered {
    /// The parcel lands on `day` and holds as much oil as the refinery takes in `hours`.
    fn new(
        works: &Works,
        month: u64,
        [day, hours]: [usize; 2],
        ways: Vec<Way>,
    ) -> Result<Self, String> {
        if day >= DAYS {
            return Err("the parcel lands behind the last day".into());
        }
        let printed = Weeks::of(works, &Outside::new(month, DAYS), ways);
        let gasoline = STOCKS.iter().position(|stock| stock.name == "gasoline");
        let gasoline = gasoline.ok_or("no tank for gasoline")?;
        let owes = cheapest(rins::law(YEAR)?.standards, rins::CARD);
        let owes = rins::usd_a_ton(&owes.map_err(|why| why.to_string())?);
        let owes = (owes * 100.0).ceil() as i128;
        let kg = hours as i128 * printed.hour_kg;
        Ok(Self {
            decides: printed.less(gasoline, owes),
            printed,
            owes,
            parcel: Parcel { day, kg },
            micro_bbl: micro_bbl(kg, crudes::merey().gravity()),
            without: Default::default(),
        })
    }

    fn without(&self, at: usize) -> Result<&Planned, Unpriced> {
        let plan = || self.decides.plan(&self.decides.committed, PARTS[at]);
        self.without[at]
            .get_or_init(plan)
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Dollars for a barrel of this cargo: the middle between the proven bounds. And which of [`PARTS`] had room for it. A cargo that the refinery cannot run
    /// in any way has no worth, and not one of nothing.
    fn worth(&self, cargo: &Mixed) -> Result<(f64, usize), String> {
        cargo.runs()?;
        let weeks = Weeks {
            ways: cargo.ways.clone(),
            ..self.decides.clone()
        };
        let parcels = [&weeks.committed[..], &[self.parcel]].concat();
        let priced = finest(|at| {
            let with = weeks.plan(&parcels, PARTS[at])?;
            Ok((bid(self.without(at)?, &with, self.micro_bbl)?, at))
        });
        let (bid, at) = priced.map_err(|why| why.to_string())?;
        let bounds = bid.p_star_bounds().map(|rate| {
            let (above, below) = rate.as_ratio();
            above as f64 / below as f64 / 1e6
        });
        Ok(((bounds[0] + bounds[1]) / 2.0, at))
    }

    /// What a barrel of the usual crude counts that is left in its tank, dollars.
    fn usual(&self) -> f64 {
        let ton = micro_bbl(1000, crudes::leona().gravity()) as f64 / 1e6;
        self.printed.ends[CRUDE] as f64 / 100.0 / ton
    }
}

/// The coarsest parts that one of these prices needed.
fn coarsest(at: &[usize]) -> i128 {
    PARTS[at.iter().copied().max().unwrap_or(0)]
}

/// The ways to run on the usual crude alone, and for each of these cargos those with the cargo beside them. A cargo that is no crude has none of these.
fn cargos(works: &Works, misses: &[[f64; MISSES]]) -> (Vec<Way>, Vec<Mixed>) {
    works.prepare(&MENU);
    let usual = mixed(works, crudes::merey(), &SHARES[..1], &MENU).ways;
    let each = at_once(misses, |misses| match cargo(crudes::merey(), *misses) {
        Ok(cargo) => {
            let mut found = mixed(works, &cargo, &SHARES[1..], &MENU);
            found.ways = [&usual[..], &found.ways].concat();
            found
        }
        Err(why) => Mixed {
            refused: vec![("cargo".into(), why)],
            ..Mixed::default()
        },
    });
    (usual, each)
}

/// What a parcel of Merey may cost in a month of the game: first where 90 in 100 such cargos should lie and what the refinery refuses, and then a card for
/// each kind of prices.
pub fn month(works: &Works, month: u64, lands: [usize; 2]) -> Result<Vec<String>, String> {
    let tried = lands[0] < TRIED_DAYS && (TRIED_HOURS[0]..=TRIED_HOURS[1]).contains(&lands[1]);
    let sides = sides();
    let (_, sides) = cargos(works, &sides[..if tried { sides.len() } else { 1 }]);
    let paper = &sides[0];
    paper.runs()?;
    let offered = Offered::new(works, month, lands, paper.ways.clone())?;
    let mut ranged = format!(
        "\"no_range\":\"it was tried for parcels that land on day 0 to {} and last {} to {} hours\"",
        TRIED_DAYS - 1,
        TRIED_HOURS[0],
        TRIED_HOURS[1]
    );
    if tried {
        let worths = at_once(&sides, |side| offered.worth(side));
        ranged = match worths.into_iter().collect::<Result<Vec<_>, _>>() {
            Ok(worths) => {
                let (worths, at): (Vec<_>, Vec<_>) = worths.into_iter().unzip();
                let [low, high] = range(&worths);
                let worths = worths.iter().map(|worth| format!("{worth:.4}"));
                let refused = sides.iter().map(|side| side.refused.len());
                format!(
                    "\"ninety_in_100_usd_a_barrel\":[{low:.4},{high:.4}],\"sides_usd_a_barrel\":{},\"parts\":{},\"refused_of_sides\":{}",
                    list(worths),
                    coarsest(&at),
                    list(refused)
                )
            }
            Err(why) => {
                let why = format!("a cargo that misses its papers has no price here: {why}");
                format!("\"no_range\":{}", quoted(&why))
            }
        };
    }
    let refused = paper.refused.iter();
    let refused = refused.map(|(name, why)| format!("[{},{}]", quoted(name), quoted(why)));
    let first = [
        format!("\"month\":{month}"),
        "\"crude\":\"merey\"".into(),
        format!("\"day\":{}", offered.parcel.day),
        format!("\"barrels\":{}", offered.micro_bbl / 1_000_000),
        ranged,
        format!(
            "\"a_barrel_of_usual_crude_left_counts_usd\":{:.4}",
            offered.usual()
        ),
        format!(
            "\"certificates_usd_a_ton_of_gasoline\":{:.2}",
            offered.owes as f64 / 100.0
        ),
        format!("\"shares\":{}", list(SHARES)),
        format!("\"ways\":{}", paper.ways.len()),
        format!("\"refused\":{}", list(refused)),
    ];
    let mut lines = vec![format!("{{{}}}", first.join(","))];
    let after = format!("after the fuel certificates of {YEAR}");
    let both = [
        (after.as_str(), true, &offered.decides),
        ("as printed", false, &offered.printed),
    ];
    for (prices, decides, weeks) in both {
        let (parcel, barrels) = (offered.parcel, offered.micro_bbl);
        let card = card(weeks, parcel, barrels).map_err(|why| why.to_string())?;
        let gravity = crudes::merey().gravity();
        let line = told(prices, decides, weeks, parcel, gravity, &card);
        lines.push(line.map_err(|why| format!("{why:?}"))?);
    }
    Ok(lines)
}

/// A cargo of the trial, and what nobody but the trial knows of it.
struct Drawn {
    month: u64,
    /// The day on which it lands, and the hours for which it would last.
    lands: [usize; 2],
    misses: [f64; MISSES],
}

impl Drawn {
    fn new(dice: &mut Dice) -> Self {
        Self {
            month: 1 + dice.below(1_000_000) as u64,
            // With 150 thousandths of it a parcel for 60 hours lasts 17 days.
            lands: [
                dice.below(TRIED_DAYS as u64) as usize,
                TRIED_HOURS[0] + 10 * dice.below(3) as usize,
            ],
            misses: std::array::from_fn(|_| SPREAD * normal(dice)),
        }
    }
}

/// A number of a normal distribution around nothing with a spread of one (Box and Muller).
fn normal(dice: &mut Dice) -> f64 {
    const SIDES: u64 = 1 << 52;
    let mut part = || (dice.below(SIDES) as f64 + 0.5) / SIDES as f64;
    (-2.0 * part().ln()).sqrt() * (std::f64::consts::TAU * part()).cos()
}

/// How often the range holds: each parcel has a month, a day and a size of its own, and cuts that are not its papers'.
/// All PARCELS are drawn, and those from FIRST to LAST are judged, so that several machines can share a trial and still draw the same cargos.
pub fn trial(
    works: &Works,
    parcels: usize,
    seed: u64,
    [first, last]: [usize; 2],
) -> Result<Vec<String>, String> {
    if first == 0 || first > last || last > parcels {
        return Err(format!(
            "there are no parcels {first} to {last} among {parcels}"
        ));
    }
    let mut dice = Dice(seed);
    let drawn: Vec<_> = (0..parcels).map(|_| Drawn::new(&mut dice)).collect();
    let drawn = &drawn[first - 1..last];
    let mut misses = sides();
    let papers = misses.len();
    misses.extend(drawn.iter().map(|one| one.misses));
    let (usual, all) = cargos(works, &misses);
    let (papers, truths) = all.split_at(papers);
    let pairs: Vec<_> = drawn.iter().zip(truths).collect();
    let judge = |(drawn, truth): &(&Drawn, &Mixed)| -> Result<(bool, String), String> {
        let offered = Offered::new(works, drawn.month, drawn.lands, usual.clone())?;
        let worth = |cargo: &Mixed| offered.worth(cargo);
        // A cargo that nobody can price lies outside, and so does each one of a month without a range.
        let sides = papers.iter().map(worth).collect::<Result<Vec<_>, _>>();
        let truth_worth = worth(truth);
        let used: Vec<_> = sides
            .iter()
            .flatten()
            .chain(&truth_worth)
            .map(|(_, at)| *at)
            .collect();
        let sides = sides.map(|sides| {
            sides
                .into_iter()
                .map(|(worth, _)| worth)
                .collect::<Vec<_>>()
        });
        let ends = sides.as_ref().map(|worths| range(worths));
        let told = |found: Result<String, &String>| found.unwrap_or_else(|why| quoted(why));
        let worth = truth_worth.map(|(worth, _)| worth);
        let inside = match (&ends, &worth) {
            (Ok([low, high]), Ok(worth)) => (low..=high).contains(&worth),
            _ => false,
        };
        let ends = told(ends.map(|[low, high]| format!("[{low:.4},{high:.4}]")));
        let paper = told(sides.as_ref().map(|worths| format!("{:.4}", worths[0])));
        let worth = told(worth.as_ref().map(|worth| format!("{worth:.4}")));
        let misses = drawn.misses.map(|miss| format!("{miss:.4}"));
        let line = [
            format!("\"month\":{}", drawn.month),
            format!("\"day\":{},\"hours\":{}", drawn.lands[0], drawn.lands[1]),
            format!("\"paper\":{paper},\"range\":{ends}"),
            format!("\"worth\":{worth},\"inside\":{inside}"),
            format!(
                "\"ways\":{},\"parts\":{}",
                truth.ways.len(),
                coarsest(&used)
            ),
            format!("\"misses\":{}", list(misses)),
        ];
        Ok((inside, line.join(",")))
    };
    let judged = at_once(&pairs, judge);
    let judged = judged.into_iter().collect::<Result<Vec<_>, _>>()?;
    let inside = judged.iter().filter(|(inside, _)| *inside).count();
    let numbered = (first..).zip(judged);
    let mut lines: Vec<_> = numbered
        .map(|(number, (_, line))| format!("{{\"parcel\":{number},{line}}}"))
        .collect();
    lines.push(format!(
        "{{\"seed\":{seed},\"parcels\":{parcels},\"judged\":[{first},{last}],\"inside\":{inside}}}"
    ));
    Ok(lines)
}
