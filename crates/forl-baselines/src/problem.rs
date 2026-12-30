//! Days of a plant as a linear problem.
//!
//! A day has two steps. In the morning the jetty loads what the tanks hold. Through the day the plant runs, and a ship may land. Amounts are
//! kilograms, and an hour of feed is rounded up to whole ones. Money is thousandths of a cent, so the price of a kilogram is that of a ton in cents.

use crate::terms::{FEED, FG_IN_A_KG, Setting, Site, up_to_a_kg};
use forl_opt::horizon::Among;
use forl_plan::horizon::{Activity, Day, Horizon, Offer, Stock, Yield};
use forl_plan::{Digest32, Q};

/// Yields are rounded up to a millionth of the feed, so the problem makes at least what the plant makes.
pub const GRID: i128 = 1_000_000;
pub const PIVOTS: u64 = 20_000;
/// A longer list of settings than this comes into the solver's table one setting at a time, where it pays.
pub const TABLE: usize = 16;

/// The solver for a list of settings, by their places in it. A horizon's first activities are the runs.
pub(crate) fn among(runs: &[usize]) -> Among<'_> {
    let choices = if runs.len() > TABLE { runs } else { &[] };
    Among {
        choices,
        pivots: PIVOTS,
    }
}

/// One day as the problem sees it.
#[derive(Clone, Debug)]
pub(crate) struct Ahead<const N: usize> {
    /// Cents for a ton.
    pub prices: [i128; N],
    /// Hours of feed that land.
    pub ship: u32,
}

/// The parts of the problem that every day shares. After the tanks stands one more stock: the feed that the plant could have taken while it stood. Only
/// so much can find no room when a ship comes.
pub(crate) struct Plant<'a, P: Site<N>, const N: usize> {
    pub site: &'a P,
    pub settings: &'a [P::Setting],
    /// Kilograms of feed in an hour.
    pub hour: i128,
}

impl<'a, P: Site<N>, const N: usize> Plant<'a, P, N> {
    pub fn new(site: &'a P, settings: &'a [P::Setting]) -> Self {
        let hour = up_to_a_kg(site.terms().feed_fg);
        Self {
            site,
            settings,
            hour,
        }
    }

    /// What an hour of each setting makes of every product, fg.
    pub fn makes(&self) -> Result<Vec<Vec<i128>>, String> {
        let row = |setting: &P::Setting| {
            let hour = self.site.makes(*setting)?;
            Ok(hour.fg[1..].iter().map(|fg| *fg as i128).collect())
        };
        self.settings.iter().map(row).collect()
    }

    /// The columns of a step: a run under each setting, a sale of each product, standing still, and feed that stays on its ship.
    fn activities(&self) -> Result<Vec<Activity>, String> {
        let one = |name: String, feed| Activity {
            name,
            feed,
            besides: vec![],
            lead: 0,
            loads: vec![],
            yields: vec![],
        };
        let run = |setting: &P::Setting| {
            let hour = self.site.makes(*setting)?;
            let mut lost = GRID;
            let mut yields = Vec::new();
            for (stock, &made) in hour.fg.iter().enumerate().skip(1) {
                let share = -(-(made as i128) * GRID).div_euclid(self.hour * FG_IN_A_KG);
                lost -= share;
                let share = Q::new(share, GRID).map_err(|why| format!("{why:?}"))?;
                yields.push(Yield::exact(stock, share));
            }
            let lost = Q::new(lost, GRID).map_err(|why| format!("{why:?}"))?;
            yields.push(Yield {
                stock: None,
                ..Yield::exact(0, lost)
            });
            let name = format!("run-{setting}").replace('/', "-");
            Ok(Activity {
                loads: vec![(0, Q::ONE)],
                yields,
                ..one(name, Some(FEED))
            })
        };
        let mut all = self
            .settings
            .iter()
            .map(run)
            .collect::<Result<Vec<_>, String>>()?;
        let names = self.site.terms().names;
        all.extend((1..N).map(|k| one(format!("sell-{}", names[k]), Some(k))));
        all.push(Activity {
            loads: vec![(0, Q::ONE)],
            yields: vec![Yield::exact(N, Q::ONE)],
            ..one("stand".into(), None)
        });
        all.push(Activity {
            besides: vec![(N, Q::ONE)],
            ..one("leave-on-the-ship".into(), Some(FEED))
        });
        Ok(all)
    }

    /// `room` is what each tank may hold at most, `opening` what it holds now, and `last` what a stock is worth after the last day.
    pub fn horizon(
        &self,
        days: &[Ahead<N>],
        opening: [i128; N],
        room: [i128; N],
        stood: i128,
        last: [i128; N],
    ) -> Result<Horizon, String> {
        let terms = self.site.terms();
        let whole_day = 24 * self.hour;
        let worth = |prices: [i128; N]| [&prices[..], &[0]].concat();
        let closed = Offer {
            maximum: Some(0),
            profit: 0,
        };
        let step = |day: &Ahead<N>, loads: bool| {
            let ship = i128::from(day.ship) * self.hour;
            let open = |maximum, profit| Offer {
                maximum: Some(maximum),
                profit,
            };
            let mut offers = Vec::new();
            for setting in self.settings {
                // Rounded in the player's favour, like all of this.
                let wear = 1000 * i128::from(self.site.wear_cents(setting.inlet()));
                offers.push(if loads {
                    closed
                } else {
                    open(whole_day, -wear.div_euclid(self.hour))
                });
            }
            for (stock, &price) in day.prices.iter().enumerate().skip(1) {
                let most = up_to_a_kg(terms.jetty_fg[stock]);
                offers.push(if loads { open(most, price) } else { closed });
            }
            if loads {
                offers.extend([closed, closed]);
            } else {
                offers.extend([open(whole_day, 0), open(ship, day.prices[FEED])]);
            }
            Day {
                limits: vec![if loads { 0 } else { whole_day }],
                arrivals: if loads || ship == 0 {
                    vec![]
                } else {
                    vec![(FEED, ship)]
                },
                offers,
                marks: worth(day.prices),
            }
        };
        let tanks = terms.names.iter().zip(room).map(|(name, room)| Stock {
            name: (*name).into(),
            minimum: 0,
            maximum: room,
        });
        let idle = Stock {
            name: "stood".into(),
            minimum: 0,
            maximum: stood + days.len() as i128 * whole_day,
        };
        Ok(Horizon {
            context: Digest32::of("forl.baselines.ahead.v1", &[]),
            units: vec!["plant".into()],
            stocks: tanks.chain([idle]).collect(),
            activities: self.activities()?,
            days: days
                .iter()
                .flat_map(|day| [step(day, true), step(day, false)])
                .collect(),
            opening: [&opening[..], &[stood]].concat(),
            closing: worth(last),
            overnight: false,
        })
    }

    /// Kilograms that a tank has room for, rounded up. That of the feed is so many whole hours.
    pub fn room(&self, stock: usize) -> i128 {
        let terms = self.site.terms();
        match stock {
            FEED => i128::from(terms.room_hours[FEED]) * self.hour,
            _ => up_to_a_kg(terms.room_fg[stock]),
        }
    }
}
