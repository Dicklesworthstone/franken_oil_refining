//! A season card that a stranger can read (RC-11.2).
//!
//! `provisional_card` plays 20 months of 30 days once with each cast of `provisional_casts` and prints the card.
//! `provisional_card card SEEDS DAYS WORKERS` does the same for other numbers, and `all` in place of `card` prints three files: the card, one
//! row for each season, and both as JSON. The number of seeds is fixed before the run. Looking at the result and then adding seeds would
//! make luck look like skill.
//!
//! `provisional_card replay SEED CAST DAYS` plays one season again and prints its digest, which is the one on the card.
//!
//! With `weekly` as the last word, all of them play the weekly month instead (RC-11.4). `provisional_card rules SEEDS WORKERS` finds the
//! rule's patience for it: it plays every setting on the months from 1001 on, which the card never plays, and prints how each did.
//!
//! Everything on the card is made up: the plant, the prices, the cargoes and the outages.
#[allow(dead_code)]
#[path = "provisional_ceiling.rs"]
pub mod ceiling;

use casts::money::desk::season::Materials;
use casts::{Cast, Kind, Luck, Patience, Played, each, outside_of, play};
use forl_gym_contract::observation_types::Digest32;
pub use ceiling::casts;
use ceiling::{CASTS, cents, shares};
use forl_plan::Q;
use forl_world::provisional::{GATE_ELIGIBLE, LANE};
use std::fmt::Write;
use std::ops::RangeInclusive;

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

    /// Numbers that need all months at once, and where they lie when the months are drawn again.
    pub fn drawn_again<T: Copy, const N: usize>(rows: &[T], again: usize, of: impl Fn(&[T]) -> Option<[f64; N]>) -> Option<[Reading; N]> {
        let found = of(rows)?;
        let mut dice = Dice(rows.len() as u64);
        let mut pick = rows.to_vec();
        let mut drawn: [Vec<f64>; N] = std::array::from_fn(|_| Vec::new());
        for _ in 0..again {
            pick.iter_mut().for_each(|row| *row = rows[dice.below(rows.len())]);
            drawn.iter_mut().zip(of(&pick)?).for_each(|(list, value)| list.push(value));
        }
        drawn.iter_mut().for_each(|list| list.sort_by(f64::total_cmp));
        Some(std::array::from_fn(|k| Reading { value: found[k], low: quantile(&drawn[k], 0.025), high: quantile(&drawn[k], 0.975) }))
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
use paired::{Comparison, Reading, compare, drawn_again};

const AGAIN: usize = 1000;
/// Whom the planner is compared with. The one that is hardest to beat comes first.
const OTHERS: [Cast; 4] = [Cast::Rule, Cast::Idle, Cast::Scripted, Cast::Holder];
pub struct Study {
    pub seeds: Vec<u64>,
    pub days: usize,
    /// Every season in the order of the seeds and of `Cast::ALL`. One that stopped early says why.
    pub seasons: Vec<Result<Played, String>>,
    /// For each seed, what no manager earns more than, and the digest of the multipliers that prove it. Or why there is none.
    pub ceilings: Vec<Result<(Q, Digest32), String>>,
    pub kind: Kind,
}

/// How much was possible, over the whole months that have a ceiling.
pub struct Headroom {
    pub months: usize,
    /// Means in cents: the ceiling, and how far the best cast stayed below it.
    pub most: f64,
    pub gap: f64,
    /// How much of what idle left to earn each cast got, in the order of `Cast::ALL`.
    pub shares: [Reading; CASTS],
}
impl Headroom {
    /// A ceiling that nobody comes near says little about skill.
    pub fn loose(&self) -> bool {
        self.shares.iter().all(|share| share.value < 1.0 / 3.0)
    }
}

impl Study {
    pub fn run(m: &Materials, seeds: u64, days: usize, workers: usize) -> Self {
        Self::of(ceiling::study(m, seeds, days, workers), days)
    }
    /// The same for months of either kind, from one number to another.
    pub fn run_of(m: &Materials, kind: Kind, seeds: RangeInclusive<u64>, days: usize, workers: usize) -> Self {
        Self { kind, ..Self::of(ceiling::study_of(m, kind, seeds, days, workers), days) }
    }
    /// A season whose books do not add up counts no more than one that stopped early.
    pub fn of(months: Vec<ceiling::Month>, days: usize) -> Self {
        let mut study = Self { seeds: Vec::new(), days, seasons: Vec::new(), ceilings: Vec::new(), kind: Kind::Plain };
        for month in months {
            study.seeds.push(month.seed);
            study.ceilings.push(month.ceiling);
            study.seasons.extend(month.seasons.into_iter().map(|season| match season? {
                (played, None) => Ok(played),
                (_, Some(wrong)) => Err(format!("its books do not add up: {wrong}")),
            }));
        }
        study
    }
    /// The seeds without a ceiling.
    fn unbounded(&self) -> Vec<u64> {
        self.seeds.iter().zip(&self.ceilings).filter(|(_, ceiling)| ceiling.is_err()).map(|(&seed, _)| seed).collect()
    }
    pub fn headroom(&self) -> Option<Headroom> {
        let rows: Vec<ceiling::Row> = self
            .whole()
            .into_iter()
            .filter_map(|month| {
                let place = self.seeds.iter().position(|&seed| seed == month[0].seed)?;
                let most = cents(self.ceilings[place].as_ref().ok()?.0);
                Some(std::array::from_fn(|k| if k == 0 { most } else { cents(month[k - 1].earned) }))
            })
            .collect();
        let shares = drawn_again(&rows, AGAIN, shares)?;
        let gap = |row: &ceiling::Row| row[0] - row[1..].iter().copied().fold(f64::MIN, f64::max);
        Some(Headroom { months: rows.len(), most: paired::mean(rows.iter().map(|row| row[0])), gap: paired::mean(rows.iter().map(gap)), shares })
    }
    /// The months that all casts finished. No other month counts for any of them.
    pub fn whole(&self) -> Vec<[&Played; CASTS]> {
        let month = |rows: &'_ [Result<Played, String>]| -> Option<[usize; CASTS]> {
            rows.iter().all(Result::is_ok).then(|| std::array::from_fn(|k| k))
        };
        self.seasons
            .chunks(CASTS)
            .filter_map(|rows| month(rows).map(|casts| casts.map(|k| rows[k].as_ref().expect("a whole season"))))
            .collect()
    }
    /// What the planner, another cast and the holder earned in every whole month.
    fn rows(&self, other: Cast) -> Vec<paired::Row> {
        let place = |cast: Cast| Cast::ALL.iter().position(|&one| one == cast).expect("one of them");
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
        line(format!("SEASON CARD, a synthetic rehearsal: lane={LANE} gate_eligible={GATE_ELIGIBLE}"));
        line("The plant, prices, cargoes and outages are made up. Nothing here was measured in a refinery.".into());
        line(format!("{} months of {} days. Five managers (casts) play each month once and meet the same cargoes, outages and prices.", self.seeds.len(), self.days));
        line("The number of months was fixed before the run. Money is in cents: the plant is tiny, 34 g of oil an hour.".into());
        if let (Some(first), Some(last)) = (self.seeds.first().filter(|&&first| first > 1), self.seeds.last()) {
            line(format!("They are the months {first} to {last}."));
        }
        let weekly = self.kind == Kind::Weekly;
        if weekly {
            line("The weekly month: the product's price has a weekly shape, and on 3 days of 10 no barge comes.".into());
            line("Everybody is told both a week ahead. The steps by which prices move from day to day are news to all.".into());
        }
        for (name, does) in [
            ("idle", "gives no orders: the unit runs until its product tank is full; cargoes still come and are paid for"),
            ("scripted", "follows a calendar written before the month"),
            ("planner", if weekly {
                "plans again every morning from the gauges, the prices and what is told of the week ahead"
            } else {
                "plans again every morning from the gauges and the prices of that morning"
            }),
            ("holder", "stops the unit, sells nothing and hopes that prices rise"),
            ("rule", if weekly {
                "runs flat out if the best price in its sight pays for it, and sells unless a better one is coming"
            } else {
                "runs the unit flat out on days when that pays, else stops it, and sells everything twice a day"
            }),
        ] {
            line(format!("  {name:<10}{does}"));
        }
        for (k, played) in self.seasons.iter().enumerate() {
            if let Err(why) = played {
                line(format!("LEFT OUT for all casts: month {}, {}: {why}", self.seeds[k / CASTS], Cast::ALL[k % CASTS].name()));
            }
        }
        if whole.len() < 4 {
            line(format!("Only {} whole months. Too few to compare.", whole.len()));
            return card;
        }
        line(String::new());
        line(format!(
            "{:<10}{:>9}{:>10}{:>10}{:>16}{:>18}{:>11}{:>10}{:>14}",
            "a month", "earned", "sales", "cargoes", "stock at start", "stock at the end", "oil run", "sold", "best of 5 in"
        ));
        let best = |month: &[&Played; CASTS]| (0..CASTS).max_by_key(|&k| month[k].earned.round_even()).expect("some casts");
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
        line("What does not fit in a tank stays on the ship and is not paid for, so a cast that runs less oil pays for less.".into());
        line(String::new());
        line("Price luck: stock gains or loses worth when prices move, whatever a cast does. The holder shows how much.".into());
        for other in OTHERS {
            let c = self.against(other);
            line(format!("planner less {}, per month: {} (95% interval)", other.name(), reading(c.difference)));
            line(format!("  with the price luck taken out: {}", reading(c.adjusted)));
            line(format!("  Playing the same months was worth {} times as many months played apart.", factor(c.pairing)));
            line(format!("  Taking the price luck out was worth {} times as many months.", factor(c.exposure)));
        }
        let bar = self.against(Cast::Rule).adjusted;
        line(if weekly {
            format!("The rule is the bar, the best of {} settings on other months. Does planning earn more, without price luck?", Patience::all().len())
        } else {
            "The rule is the bar: one glance at the prices each morning. Does planning earn more, without price luck?".into()
        });
        line(match (bar.low > 0.0, bar.high < 0.0) {
            (true, _) => format!("  Yes. The planner is ahead by {}.", reading(bar)),
            (_, true) => format!("  NO, it earns less. The planner is ahead by {}.", reading(bar)),
            _ => format!("  NOT SHOWN. The planner is ahead by {}, and that interval holds zero.", reading(bar)),
        });
        let foil = self.against(Cast::Holder).adjusted;
        line("The holder is the foil: it only hopes, so it should not win. Does it beat the planner without price luck?".into());
        line(match (foil.low > 0.0, foil.high < 0.0) {
            (true, _) => format!("  No. The planner is ahead by {}.", reading(foil)),
            (_, true) => format!("  YES. The planner is ahead by {}. Open a bead before anyone sees this card.", reading(foil)),
            _ => format!("  UNDECIDED. The planner is ahead by {}, and that interval holds zero.", reading(foil)),
        });
        means.sort_by(|one, other| other.0.total_cmp(&one.0));
        let order: Vec<_> = means.iter().map(|(earned, cast)| format!("{} {earned:+.2}", cast.name())).collect();
        line(format!("In order: {}.", order.join(", ")));
        line(String::new());
        if let Some(room) = self.headroom() {
            line(format!(
                "The most that anyone could have earned (unscored, synthetic): {:+.2} a month, proved for {} of {} months.",
                room.most,
                room.months,
                self.seeds.len()
            ));
            line(format!("  In each month the best of them stayed below that month's ceiling, by {:.2} on average.", room.gap));
            for (cast, share) in Cast::ALL.iter().zip(room.shares).skip(1) {
                let [value, low, high] = [share.value, share.low, share.high].map(|part| format!("{:.0}%", 100.0 * part));
                line(format!("  {:<10}{value:>5} [{low}, {high}] of the way from what idle earned up to the ceiling", cast.name()));
            }
            line("  It takes knowing every price, cargo and outage beforehand, so a low share is not bad management.".into());
            if room.loose() {
                line("  LOOSE: nobody got a third of the way, so this ceiling says little about skill.".into());
            }
        }
        let unbounded = self.unbounded();
        if !unbounded.is_empty() {
            let named: Vec<_> = unbounded.iter().take(5).map(u64::to_string).collect();
            let more = if unbounded.len() > 5 { ", ..." } else { "" };
            line(format!("  no ceiling for {} of the months, which are left out of the shares: {}{more}", unbounded.len(), named.join(", ")));
        }
        line(String::new());
        line("gate_eligible=false on every line: this page may not be used to pass any of the project's gates.".into());
        line(if weekly {
            format!("Replay a month: `replay SEED CAST {} weekly` prints its digest, as in seasons.csv (`all` writes it).", self.days)
        } else {
            format!("Replay a month: `replay SEED CAST {}` prints its digest, which is the one in seasons.csv (`all` writes it).", self.days)
        });
        card
    }

    /// One row for each season. In whole months it also says how far the planner was ahead of this cast, in cents, and how much of that was
    /// the luck of holding stock.
    pub fn table(&self) -> String {
        let mut table = String::from(
            "seed,cast,days,season_digest,exogenous_digest,earned,opening_worth,closing_worth,sales,cargoes,ran_mg,sold_mg,planner_less_this_cents,luck_in_that_cents,ceiling,multipliers_digest,left_out\n",
        );
        let ahead = Cast::ALL.map(|cast| {
            let rows = self.rows(cast);
            let luck = if rows.len() < 4 { vec![0.0; rows.len()] } else { paired::luck(&rows) };
            rows.into_iter().zip(luck).map(|([one, other, _], luck)| [one - other, luck]).collect::<Vec<_>>()
        });
        let seeds: Vec<_> = self.whole().iter().map(|month| month[0].seed).collect();
        for (k, played) in self.seasons.iter().enumerate() {
            let (seed, cast) = (self.seeds[k / CASTS], Cast::ALL[k % CASTS].name());
            let most = match &self.ceilings[k / CASTS] {
                Ok((most, digest)) => format!("{},{digest}", most.ceil()),
                Err(_) => "no ceiling,".into(),
            };
            let row = match played {
                Ok(p) => {
                    let [opening, closing] = p.worth.map(Q::round_even);
                    let ahead = match seeds.iter().position(|&one| one == seed) {
                        Some(row) => ahead[k % CASTS][row].map(|cents| format!("{cents:.4}")).join(","),
                        None => ",".into(),
                    };
                    format!("{seed},{cast},{},{},{},{},{opening},{closing},{},{},{},{},{ahead},{most},", self.days, p.season, p.exogenous, p.earned.round_even(), p.sales.round_even(), p.cargoes.round_even(), p.ran, p.sold)
                }
                Err(why) => format!("{seed},{cast},{},,,,,,,,,,,,{most},{}", self.days, why.replace([',', '"', '\n'], " ")),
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
            _ => OTHERS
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
            let head = format!("{{\"seed\":{},\"cast\":\"{}\",\"days\":{}", self.seeds[k / CASTS], Cast::ALL[k % CASTS].name(), self.days);
            match played {
                Ok(p) => format!("{head},\"complete\":true,\"season_digest\":\"{}\",\"exogenous_digest\":\"{}\",\"earned\":{}}}", p.season, p.exogenous, p.earned.round_even()),
                Err(_) => format!("{head},\"complete\":false}}"),
            }
        });
        let month = if self.kind == Kind::Weekly { "\"month\":\"weekly\"," } else { "" };
        let headroom = self.headroom().map_or("null".into(), |room| {
            let shares = Cast::ALL.iter().zip(room.shares).map(|(cast, share)| format!("{{\"cast\":\"{}\",\"share\":{}}}", cast.name(), reading(share)));
            format!(
                "{{\"months\":{},\"mean_cents\":{:.4},\"below_it_the_best_cast_cents\":{:.4},\"loose\":{},\"shares\":[{}]}}",
                room.months,
                room.most,
                room.gap,
                room.loose(),
                shares.collect::<Vec<_>>().join(",")
            )
        });
        format!(
            "{{\"v\":1,\"schema\":\"forl.provisional_season_card.v0\",\"universe\":\"Gym\",\"data\":{{{month}\"lane\":\"{LANE}\",\"gate_eligible\":{GATE_ELIGIBLE},\"synthetic\":true,\"months\":{},\"days\":{},\"ceiling\":{headroom},\"comparisons\":[{}],\"seasons\":[{}]}},\"warnings\":[\"synthetic rehearsal\"],\"truncated\":null}}",
            self.seeds.len(),
            self.days,
            comparisons.join(","),
            seasons.collect::<Vec<_>>().join(",")
        )
    }
}

/// Play one season again from what the card says about it.
pub fn replay(m: &Materials, seed: u64, cast: &str, days: usize) -> Result<Played, String> {
    replay_of(m, Kind::Plain, seed, cast, days)
}

/// The same for a month of either kind.
pub fn replay_of(m: &Materials, kind: Kind, seed: u64, cast: &str, days: usize) -> Result<Played, String> {
    let cast = Cast::ALL.into_iter().find(|one| one.name() == cast).ok_or_else(|| format!("no cast is called {cast}"))?;
    play(m, seed, cast, &outside_of(kind, &Luck::Addressed(seed), days), days)
}

/// The first month on which the rule's patience is tried. The card plays the months from 1 on.
pub const TRIED_FROM: u64 = 1001;

/// How the rule did with one patience, over the months that it was tried on.
pub struct Tried {
    pub patience: Patience,
    /// Cents a month, and how much of the way from idling up to the ceiling that is.
    pub earned: f64,
    pub share: f64,
}

/// Every patience on the same weekly months, the best one first. An error is a season that stopped or a month without a ceiling: then no
/// setting may be chosen, because the others would have been compared on other months.
pub fn rules(m: &Materials, seeds: u64, days: usize, workers: usize) -> Result<Vec<Tried>, String> {
    let seeds: Vec<_> = (TRIED_FROM..TRIED_FROM + seeds).collect();
    let settings = Patience::all();
    let months = each(&seeds, workers, |&seed| -> Result<Vec<f64>, String> {
        let month = outside_of(Kind::Weekly, &Luck::Addressed(seed), days);
        let casts = std::iter::once(Cast::Idle).chain(settings.iter().map(|&patience| Cast::Waits(patience)));
        let mut row = casts.map(|cast| Ok(cents(play(m, seed, cast, &month, days)?.earned))).collect::<Result<Vec<_>, String>>()?;
        row.push(cents(ceiling::ceiling_of(m, seed, &month, days)?));
        Ok(row)
    });
    let months = months.into_iter().collect::<Result<Vec<_>, _>>()?;
    let mean = |k: usize| paired::mean(months.iter().map(|row| row[k]));
    let (idle, most) = (mean(0), mean(settings.len() + 1));
    let tried = |(k, patience)| Tried { patience, earned: mean(1 + k), share: (mean(1 + k) - idle) / (most - idle) };
    let mut tried: Vec<_> = settings.iter().copied().enumerate().map(tried).collect();
    tried.sort_by(|one, other| other.earned.total_cmp(&one.earned));
    Ok(tried)
}

#[allow(dead_code, reason = "the tests include this file")]
fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let number = |text: &str| text.parse::<u64>().map_err(|_| format!("not a number: {text}"));
    let m = Materials::new();
    let (args, kind) = match args.split_last() {
        Some((last, before)) if last == "weekly" => (before, Kind::Weekly),
        _ => (&args[..], Kind::Plain),
    };
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["replay", seed, cast, days] => println!("{}", replay_of(&m, kind, number(seed)?, cast, number(days)? as usize)?.season),
        ["rules", seeds, workers] => {
            println!("# file rules.csv");
            println!("ahead_days,least_hundredths_of_a_cent,room_tenths_of_a_day,months,earned_cents,share");
            for Tried { patience: Patience { ahead, least, room }, earned, share } in rules(&m, number(seeds)?, 30, number(workers)? as usize)? {
                println!("{ahead},{least},{room},{seeds},{earned:.4},{share:.4}");
            }
        }
        [] | ["card" | "all", ..] if args.len() <= 4 => {
            let months = match args.get(1).map(|text| text.split_once('-').unwrap_or(("1", text))) {
                Some((first, last)) => number(first)?..=number(last)?,
                None => 1..=20,
            };
            let mut given = [30, std::thread::available_parallelism().map_or(1, usize::from) as u64];
            for (place, text) in given.iter_mut().zip(args.iter().skip(2)) {
                *place = number(text)?;
            }
            let study = Study::run_of(&m, kind, months, given[0] as usize, given[1] as usize);
            if args.first().is_some_and(|what| what == "all") {
                print!("# file card.txt\n{}# file seasons.csv\n{}# file card.json\n{}\n", study.card(), study.table(), study.json());
            } else {
                print!("{}", study.card());
            }
        }
        _ => return Err("usage: provisional_card [card|all [SEEDS] [DAYS] [WORKERS]] [weekly] | replay SEED CAST DAYS [weekly] | rules SEEDS WORKERS".into()),
    }
    Ok(())
}
