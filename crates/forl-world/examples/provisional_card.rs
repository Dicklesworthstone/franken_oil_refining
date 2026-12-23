//! A season card that a stranger can read (RC-11.2).
//!
//! `provisional_card` plays 200 months of 30 days once with each of the four casts of `provisional_casts` and prints the card.
//! `provisional_card card SEEDS DAYS WORKERS` does the same for other numbers, and `all` in place of `card` prints three files: the card, one
//! row for each season, and both as JSON. The number of seeds is fixed before the run. Looking at the result and then adding seeds would
//! make luck look like skill.
//!
//! `provisional_card replay SEED CAST DAYS` plays one season again and prints its digest, which is the one on the card.
//!
//! Everything on the card is made up: the plant, the prices, the cargoes and the outages.
#[allow(dead_code)]
#[path = "provisional_casts.rs"]
pub mod casts;

use casts::money::desk::season::Materials;
use casts::{Cast, Luck, Played, outside, play, play_each};
use forl_plan::Q;
use forl_world::provisional::{GATE_ELIGIBLE, LANE};
use std::fmt::Write;

/// What two casts did on the same seeds, and how much of it was luck.
pub mod paired {
    /// One seed: what the one cast earned, what the other earned, and what somebody earned who only held stock.
    pub type Row = [f64; 3];

    /// A number, and where it lies in 95 of 100 studies like this one.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Reading {
        pub value: f64,
        pub low: f64,
        pub high: f64,
    }

    #[derive(Clone, Copy, Debug)]
    pub struct Comparison {
        /// The mean difference between the two casts.
        pub difference: Reading,
        /// The same without what holding stock earned.
        pub adjusted: Reading,
        /// How many times smaller the variance is because both casts met the same months.
        pub pairing: Reading,
        /// How many times smaller again without what holding stock earned.
        pub exposure: Reading,
    }

    pub fn mean(values: impl ExactSizeIterator<Item = f64>) -> f64 {
        let count = values.len() as f64;
        values.sum::<f64>() / count
    }
    pub fn variance(values: impl ExactSizeIterator<Item = f64> + Clone) -> f64 {
        let (count, centre) = (values.len() as f64, mean(values.clone()));
        values.map(|value| (value - centre).powi(2)).sum::<f64>() / (count - 1.0)
    }

    /// By how much the difference grows when holding stock earns one more.
    pub fn slope(rows: &[Row]) -> f64 {
        let centre = mean(rows.iter().map(|row| row[2]));
        let (mut both, mut square) = (0.0, 0.0);
        for [one, other, held] in rows {
            both += (one - other) * (held - centre);
            square += (held - centre).powi(2);
        }
        if square > 0.0 { both / square } else { 0.0 }
    }

    /// How much of each difference is what holding stock earned, which is nothing on average. Each half of the seeds takes its slope from the
    /// other half. A slope from the same seeds would bend the mean towards itself.
    pub fn luck(rows: &[Row]) -> Vec<f64> {
        let (first, second) = rows.split_at(rows.len() / 2);
        let part = |rows: &[Row], slope: f64| rows.iter().map(|row| slope * row[2]).collect::<Vec<_>>();
        [part(first, slope(second)), part(second, slope(first))].concat()
    }
    /// The differences without that part.
    pub fn adjusted(rows: &[Row]) -> Vec<f64> {
        rows.iter().zip(luck(rows)).map(|([one, other, _], luck)| one - other - luck).collect()
    }

    /// Mean and standard error of the differences, then of the adjusted ones, then the two factors.
    fn numbers(rows: &[Row]) -> [f64; 6] {
        let of = |k: usize| variance(rows.iter().map(move |row| row[k]));
        let plain = rows.iter().map(|row| row[0] - row[1]);
        let less = adjusted(rows);
        let (spread, left) = (variance(plain.clone()), variance(less.iter().copied()));
        let count = rows.len() as f64;
        [mean(plain), (spread / count).sqrt(), mean(less.iter().copied()), (left / count).sqrt(), (of(0) + of(1)) / spread, spread / left]
    }

    /// Splitmix64: enough for choosing seeds again, and the same everywhere.
    pub struct Dice(pub u64);
    impl Dice {
        pub fn roll(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        }
        pub fn below(&mut self, most: usize) -> usize {
            ((u128::from(self.roll()) * most as u128) >> 64) as usize
        }
    }

    fn quantile(sorted: &[f64], share: f64) -> f64 {
        let place = share * (sorted.len() - 1) as f64;
        let (low, high) = (sorted[place.floor() as usize], sorted[place.ceil() as usize]);
        if low == high { low } else { low + (high - low) * place.fract() }
    }

    /// Compare on these seeds. Draw as many seeds again and again, all casts of a seed together, and see how far the numbers move. The two
    /// halves are drawn apart, so the slope of one never sees the other. The intervals of the two means are studentized, because the plain
    /// ones came out too short on lopsided data.
    pub fn compare(rows: &[Row], again: usize) -> Comparison {
        assert!(rows.len() >= 4, "a comparison needs at least four seeds");
        let found = numbers(rows);
        let half = rows.len() / 2;
        let mut dice = Dice(rows.len() as u64);
        let mut drawn: [Vec<f64>; 4] = Default::default();
        let mut pick = rows.to_vec();
        for _ in 0..again {
            for (k, row) in pick.iter_mut().enumerate() {
                *row = rows[if k < half { dice.below(half) } else { half + dice.below(rows.len() - half) }];
            }
            let next = numbers(&pick);
            let pull = |k: usize| if next[k + 1] > 0.0 { (next[k] - found[k]) / next[k + 1] } else { 0.0 };
            for (list, value) in drawn.iter_mut().zip([pull(0), pull(2), next[4], next[5]]) {
                list.push(value);
            }
        }
        drawn.iter_mut().for_each(|list| list.sort_by(f64::total_cmp));
        let ends = |k: usize| [quantile(&drawn[k], 0.025), quantile(&drawn[k], 0.975)];
        let around = |k: usize, [low, high]: [f64; 2]| Reading { value: found[k], low: found[k] - high * found[k + 1], high: found[k] - low * found[k + 1] };
        let plain = |value: f64, [low, high]: [f64; 2]| Reading { value, low, high };
        Comparison { difference: around(0, ends(0)), adjusted: around(2, ends(1)), pairing: plain(found[4], ends(2)), exposure: plain(found[5], ends(3)) }
    }
}
use paired::{Comparison, Reading, compare};

const AGAIN: usize = 1000;
/// Units of money in a cent: a unit is a hundredth of a cent for a kilogram, times a milligram.
const CENT: f64 = 1e8;

fn cents(amount: Q) -> f64 {
    amount.round_even() as f64 / CENT
}

pub struct Study {
    pub seeds: Vec<u64>,
    pub days: usize,
    /// Every season in the order of the seeds and of `Cast::ALL`. One that stopped early says why.
    pub seasons: Vec<Result<Played, String>>,
}

impl Study {
    pub fn run(m: &Materials, seeds: u64, days: usize, workers: usize) -> Self {
        let seeds: Vec<_> = (1..=seeds).collect();
        let seasons = play_each(m, &seeds, &Cast::ALL, days, workers);
        Self { seeds, days, seasons }
    }
    /// The months that all four casts finished. No other month counts for any of them.
    pub fn whole(&self) -> Vec<[&Played; 4]> {
        let month = |rows: &'_ [Result<Played, String>]| -> Option<[usize; 4]> { rows.iter().all(Result::is_ok).then_some([0, 1, 2, 3]) };
        self.seasons
            .chunks(4)
            .filter_map(|rows| month(rows).map(|casts| casts.map(|k| rows[k].as_ref().expect("a whole season"))))
            .collect()
    }
    /// What the planner, another cast and the holder earned in every whole month.
    fn rows(&self, other: Cast) -> Vec<paired::Row> {
        let place = |cast: Cast| Cast::ALL.iter().position(|&one| one == cast).expect("one of the four");
        let casts = [Cast::Planner, other, Cast::Holder].map(place);
        self.whole().iter().map(|month| casts.map(|k| cents(month[k].earned))).collect()
    }
    /// The planner against another cast.
    pub fn against(&self, other: Cast) -> Comparison {
        compare(&self.rows(other), AGAIN)
    }

    /// The card. Every line says that it is no result.
    pub fn card(&self) -> String {
        let whole = self.whole();
        let mut card = String::new();
        let mut line = |text: String| writeln!(card, "{text:<112} | gate_eligible={GATE_ELIGIBLE}").expect("a string takes any line");
        let reading = |r: Reading| format!("{:+.2} [{:+.2}, {:+.2}]", r.value, r.low, r.high);
        let factor = |r: Reading| format!("{:.1} [{:.1}, {:.1}]", r.value, r.low, r.high);
        line(format!("SEASON CARD, synthetic rehearsal, lane {LANE}"));
        line("The plant, prices, cargoes and outages are made up. Nothing here was measured in a refinery.".into());
        line(format!("{} months of {} days, each played once by four casts that met the same cargoes, outages and prices.", self.seeds.len(), self.days));
        line("The number of months was fixed before the run. Money is in cents: the plant is tiny, 34 g of oil an hour.".into());
        for (name, does) in [
            ("idle", "never moves; cargoes keep coming and are paid for, and the unit stops when its product tank is full"),
            ("scripted", "follows a calendar written before the month"),
            ("planner", "plans again every morning from the gauges and the prices of that morning"),
            ("holder", "stops the unit, sells nothing and hopes that prices rise"),
        ] {
            line(format!("  {name:<10}{does}"));
        }
        for (k, played) in self.seasons.iter().enumerate() {
            if let Err(why) = played {
                line(format!("INCOMPLETE and left out for all casts: month {}, {}: {why}", self.seeds[k / 4], Cast::ALL[k % 4].name()));
            }
        }
        if whole.len() < 4 {
            line(format!("Only {} whole months. Too few to compare.", whole.len()));
            return card;
        }
        line(String::new());
        line(format!(
            "{:<10}{:>9}{:>10}{:>10}{:>16}{:>18}{:>11}{:>10}{:>14}",
            "a month", "earned", "sales", "cargoes", "stock at start", "stock at the end", "oil run", "sold", "best of 4 in"
        ));
        let best = |month: &[&Played; 4]| (0..4).max_by_key(|&k| month[k].earned.round_even()).expect("four casts");
        let mut means = Vec::new();
        for (k, cast) in Cast::ALL.into_iter().enumerate() {
            let average = |of: &dyn Fn(&Played) -> f64| paired::mean(whole.iter().map(|month| of(month[k])));
            let earned = average(&|p| cents(p.earned));
            let [start, end] = [0, 1].map(|when| average(&|p| cents(p.worth[when])));
            let first = whole.iter().filter(|month| best(month) == k).count();
            let [sales, cargoes] = [average(&|p| cents(p.sales)), average(&|p| cents(p.cargoes))];
            let [ran, sold] = [average(&|p| p.ran as f64), average(&|p| p.sold as f64)].map(|mg| format!("{:.1} kg", mg / 1e6));
            line(format!(
                "{:<10}{earned:>+9.2}{sales:>10.2}{cargoes:>10.2}{start:>16.2}{end:>18.2}{ran:>11}{sold:>10}{:>14}",
                cast.name(),
                format!("{first} months")
            ));
            means.push((earned, cast));
        }
        line("Averages, in cents. Earned = sales - cargoes + stock at the end - stock at the start, at each day's prices.".into());
        line(String::new());
        for other in [Cast::Idle, Cast::Scripted, Cast::Holder] {
            let c = self.against(other);
            line(format!("planner less {}, per month: {} (95% interval)", other.name(), reading(c.difference)));
            line(format!("  with the luck of holding stock taken out: {}", reading(c.adjusted)));
            line(format!("  With other months for each cast, to be as sure takes {} times as many.", factor(c.pairing)));
            line(format!("  Without taking out that luck, {} times as many.", factor(c.exposure)));
        }
        let foil = self.against(Cast::Holder).adjusted;
        line("The holder is the foil: it only hopes. Does it beat the planner once that luck is taken out?".into());
        line(match (foil.low > 0.0, foil.high < 0.0) {
            (true, _) => format!("  No. The planner is ahead by {}.", reading(foil)),
            (_, true) => format!("  YES. The planner is ahead by {}. Open a bead before anyone sees this card.", reading(foil)),
            _ => format!("  UNDECIDED. The planner is ahead by {}, and that interval holds zero.", reading(foil)),
        });
        means.sort_by(|one, other| other.0.total_cmp(&one.0));
        let order: Vec<_> = means.iter().map(|(earned, cast)| format!("{} {earned:+.2}", cast.name())).collect();
        line(format!("In order: {}.", order.join(", ")));
        line("The most that any manager could have earned: no ceiling yet. Work on it is planned (RC-31).".into());
        line(String::new());
        line("gate_eligible=false on every line: this page may not be used to pass any of the project's gates.".into());
        line(format!("Replay a month: `replay SEED CAST {}` prints its digest, which is the one in seasons.csv (`all` writes it).", self.days));
        card
    }

    /// One row for each season. In whole months it also says how far the planner was ahead of this cast, in cents, and how much of that was
    /// the luck of holding stock.
    pub fn table(&self) -> String {
        let mut table = String::from(
            "seed,cast,days,season_digest,exogenous_digest,earned,opening_worth,closing_worth,sales,cargoes,ran_mg,sold_mg,planner_less_this_cents,luck_in_that_cents,incomplete\n",
        );
        let ahead = Cast::ALL.map(|cast| {
            let rows = self.rows(cast);
            let luck = if rows.len() < 4 { vec![0.0; rows.len()] } else { paired::luck(&rows) };
            rows.into_iter().zip(luck).map(|([one, other, _], luck)| [one - other, luck]).collect::<Vec<_>>()
        });
        let seeds: Vec<_> = self.whole().iter().map(|month| month[0].seed).collect();
        for (k, played) in self.seasons.iter().enumerate() {
            let (seed, cast) = (self.seeds[k / 4], Cast::ALL[k % 4].name());
            let row = match played {
                Ok(p) => {
                    let [opening, closing] = p.worth.map(Q::round_even);
                    let ahead = match seeds.iter().position(|&one| one == seed) {
                        Some(row) => ahead[k % 4][row].map(|cents| format!("{cents:.4}")).join(","),
                        None => ",".into(),
                    };
                    format!("{seed},{cast},{},{},{},{},{opening},{closing},{},{},{},{},{ahead},", self.days, p.season, p.exogenous, p.earned.round_even(), p.sales.round_even(), p.cargoes.round_even(), p.ran, p.sold)
                }
                Err(why) => format!("{seed},{cast},{},,,,,,,,,,,,{}", self.days, why.replace([',', '"', '\n'], " ")),
            };
            table.push_str(&row);
            table.push('\n');
        }
        table
    }

    /// The envelope of §41.6, so that the `forl` command can take the `data` part as it is. The envelope's flags are missing here, because
    /// only that command may print them.
    pub fn json(&self) -> String {
        let reading = |r: Reading| format!("{{\"value\":{:.4},\"low\":{:.4},\"high\":{:.4}}}", r.value, r.low, r.high);
        let comparisons = match self.whole().len() {
            0..4 => Vec::new(),
            _ => [Cast::Idle, Cast::Scripted, Cast::Holder]
                .map(|other| {
                    let c = self.against(other);
                    format!(
                        "{{\"cast\":\"planner\",\"against\":\"{}\",\"difference_cents\":{},\"adjusted_cents\":{},\"variance_factor_pairing\":{},\"variance_factor_exposure\":{}}}",
                        other.name(),
                        reading(c.difference),
                        reading(c.adjusted),
                        reading(c.pairing),
                        reading(c.exposure)
                    )
                })
                .to_vec(),
        };
        let seasons = self.seasons.iter().enumerate().map(|(k, played)| {
            let head = format!("{{\"seed\":{},\"cast\":\"{}\",\"days\":{}", self.seeds[k / 4], Cast::ALL[k % 4].name(), self.days);
            match played {
                Ok(p) => format!("{head},\"complete\":true,\"season_digest\":\"{}\",\"exogenous_digest\":\"{}\",\"earned\":{}}}", p.season, p.exogenous, p.earned.round_even()),
                Err(_) => format!("{head},\"complete\":false}}"),
            }
        });
        format!(
            "{{\"v\":1,\"schema\":\"forl.provisional_season_card.v0\",\"universe\":\"Gym\",\"data\":{{\"lane\":\"{LANE}\",\"gate_eligible\":{GATE_ELIGIBLE},\"synthetic\":true,\"months\":{},\"days\":{},\"ceiling\":null,\"comparisons\":[{}],\"seasons\":[{}]}},\"warnings\":[\"synthetic rehearsal\"],\"truncated\":null}}",
            self.seeds.len(),
            self.days,
            comparisons.join(","),
            seasons.collect::<Vec<_>>().join(",")
        )
    }
}

/// Play one season again from what the card says about it.
pub fn replay(m: &Materials, seed: u64, cast: &str, days: usize) -> Result<Played, String> {
    let cast = Cast::ALL.into_iter().find(|one| one.name() == cast).ok_or_else(|| format!("no cast is called {cast}"))?;
    play(m, seed, cast, &outside(&Luck::Addressed(seed), days), days)
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let number = |text: &str| text.parse::<u64>().map_err(|_| format!("not a number: {text}"));
    let m = Materials::new();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["replay", seed, cast, days] => println!("{}", replay(&m, number(seed)?, cast, number(days)? as usize)?.season),
        [] | ["card" | "all", ..] if args.len() <= 4 => {
            let usual = [200, 30, std::thread::available_parallelism().map_or(1, usize::from) as u64];
            let mut given = usual;
            for (place, text) in given.iter_mut().zip(args.iter().skip(1)) {
                *place = number(text)?;
            }
            let study = Study::run(&m, given[0], given[1] as usize, given[2] as usize);
            if args.first().is_some_and(|what| what == "all") {
                print!("# file card.txt\n{}# file seasons.csv\n{}# file card.json\n{}\n", study.card(), study.table(), study.json());
            } else {
                print!("{}", study.card());
            }
        }
        _ => return Err("usage: provisional_card [card|all [SEEDS] [DAYS] [WORKERS]] | replay SEED CAST DAYS".into()),
    }
    Ok(())
}
