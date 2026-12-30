//! The most that a month had to give.
//!
//! The ceiling knows every price and every ship. It is a proof, not an estimate: every month that can be played with the given settings is a point of
//! its problem, and `forl_opt::check` adds up multipliers that let no point earn more. The month that was played goes through the same check, row by
//! row, in exact fractions. Where the multipliers come from does not matter: bad ones make the ceiling loose, never wrong.

use crate::planner::{LOOK, Planner, known};
use crate::problem::{GRID, Plant, among};
use crate::terms::{Books, FEED, FG_IN_A_KG, Future, Setting, Site, up_to_a_kg};
use forl_opt::check::{Certificate, check};
use forl_opt::horizon::Among;
use forl_plan::Q;
use forl_plan::horizon::{Horizon, Yields};
use std::collections::BTreeMap;

/// Steps in one block of the ceiling. A plan across the cut between two blocks is as long as the planner's.
const BLOCK: usize = LOOK;

/// The menu for a ceiling: the book's flows at the inlet that suits this plant's catalyst, without those that it refuses there. The month opens with
/// `opens`.
pub fn suited<P: Site<N>, const N: usize>(
    book: &P,
    real: &P,
    opens: P::Setting,
    menu: &[P::Setting],
) -> Vec<P::Setting> {
    let inlet = Planner::new(book, menu, 1).told(real, opens).inlet();
    let suited = menu.iter().map(|setting| setting.heated(inlet));
    suited
        .filter(|setting| real.makes(*setting).is_ok())
        .collect()
}

/// A month's multipliers: what a kilogram in each tank and an hour of the plant are worth at every step.
pub struct Ceiling<'a, P: Site<N>, const N: usize> {
    site: &'a P,
    menu: &'a [P::Setting],
    future: Future<N>,
    multipliers: Vec<Q>,
}

/// What a played month earned and what nobody could have passed, in cents, by one certificate.
pub struct Bounded {
    pub most: i128,
    /// What the problem counts for the played month. Its rounding is in the player's favour, so this is a little more than was earned.
    pub counted: i128,
    pub certificate: Certificate,
}

impl<'a, P: Site<N>, const N: usize> Ceiling<'a, P, N> {
    /// # Errors
    /// A sentence that says which solve or check failed. No ceiling is printed then.
    pub fn new(site: &'a P, menu: &'a [P::Setting], future: Future<N>) -> Result<Self, String> {
        let horizon = month(&Plant::new(site, menu), &future)?;
        let runs: Vec<_> = (0..menu.len()).collect();
        let among = among(&runs);
        let rounds = worths(&horizon, among);
        let found = rounds.iter().map(|worth| {
            among.ceiling(&horizon, BLOCK, Yields::PLANNER, |cut| {
                let known = worth.get(&cut).cloned();
                known.map_or_else(|| among.cut_prices(&horizon, cut), Ok)
            })
        });
        let found = found
            .collect::<Result<Vec<_>, _>>()
            .map_err(|refusal| format!("{refusal:?}"))?;
        // Every round proves a ceiling. The lowest is the best.
        let found = found.into_iter().min_by_key(|found| found.bound);
        let found = found.ok_or("no ceiling")?;
        let multipliers = found
            .blocks
            .iter()
            .flat_map(|block| block.certificate.dual())
            .map(|price| Q::integer(price.round_even()))
            .collect();
        Ok(Self {
            site,
            menu,
            future,
            multipliers,
        })
    }

    /// The settings that a ceiling over this month counts with: the menu's and those that this player ran.
    pub fn settings(&self, played: &Books<P::Setting, N>) -> Vec<P::Setting> {
        let mut settings = self.menu.to_vec();
        settings.extend(played.ran.iter().map(|ran| ran.setting));
        settings.sort();
        settings.dedup();
        settings
    }

    /// What a ton in each tank is worth after a morning's sales and at the end of the day, day by day, in cents. Last what a ton of feed is worth that the
    /// plant could have taken while it stood.
    pub fn worths(&self) -> impl Iterator<Item = Vec<i128>> {
        // A step has one row for the plant's hours, and then one for each stock and for the hours that it stood.
        let steps = self.multipliers.chunks(N + 2);
        steps.map(|step| step[1..].iter().map(|worth| worth.floor()).collect())
    }

    /// The multipliers with every day's hours priced anew: at what the best of this problem's settings makes of a ton of feed, by the worths of that day and
    /// the exact yields. The solver works with yields on a grid of a thousandth. Its price for an hour can be too high, or so low that several settings
    /// lie above it, and either makes the ceiling looser than the worths are. No other price for the hours proves less by more than their rounding.
    fn with_exact_hours(&self, horizon: &Horizon) -> Result<Vec<Q>, forl_plan::Arithmetic> {
        let mut multipliers = self.multipliers.clone();
        let steps = multipliers.chunks_mut(horizon.stocks.len() + 1);
        for (step, day) in steps.zip(&horizon.days) {
            let (hours, worths) = step.split_first_mut().expect("a row for the hours");
            let mut best = Q::ZERO;
            for (activity, offer) in horizon.activities.iter().zip(&day.offers) {
                // Whatever takes hours takes one for an hour's feed. In the morning nothing runs.
                if activity.loads.is_empty() || offer.maximum == Some(0) {
                    continue;
                }
                let mut makes = Q::integer(offer.profit);
                if let Some(feed) = activity.feed {
                    makes = makes.sub(worths[feed])?;
                }
                for made in &activity.yields {
                    if let Some(stock) = made.stock {
                        makes = makes.add(made.nominal.mul(worths[stock])?)?;
                    }
                }
                best = best.max(makes);
            }
            *hours = Q::integer(best.ceil());
        }
        Ok(multipliers)
    }

    /// The most that anyone could have earned in this month with the menu's settings and those that this player ran.
    ///
    /// # Errors
    /// A sentence that says why the month is no point of the problem or the multipliers prove nothing.
    pub fn over(&self, played: &Books<P::Setting, N>) -> Result<Bounded, String> {
        let settings = self.settings(played);
        let plant = Plant::new(self.site, &settings);
        let horizon = month(&plant, &self.future)?;
        let days = 0..horizon.days.len();
        let window = horizon.compile(days, None, &horizon.closing, Yields::Nominal(GRID));
        let window = window.map_err(|why| format!("{why:?}"))?;
        let point = point(&plant, &horizon, played).map_err(|why| format!("{why:?}"))?;
        let multipliers = self.with_exact_hours(&horizon);
        let multipliers = multipliers.map_err(|why| format!("{why:?}"))?;
        let certificate =
            check(window.problem(), &point, &multipliers).map_err(|why| format!("{why:?}"))?;
        // Every ship is paid in full here, and what stays on it is paid back in the problem. What stood in the tanks at first counts as it does at the end.
        let terms = self.site.terms();
        let closing = self.future.closing().ok_or("a month without a morning")?;
        let ships = self.future.lands.iter().map(|&day| {
            let price = i128::from(self.future.prices[day][FEED]);
            i128::from(terms.ships.hours) * terms.feed_fg as i128 * price
        });
        let stocks = (0..N).map(|stock| played.opened_fg[stock] as i128 * closing[stock]);
        let paid = ships.chain(stocks).sum::<i128>() / FG_IN_A_KG;
        let cents = |thousandths: Q| {
            thousandths
                .sub(Q::integer(paid))
                .and_then(|rest| rest.div(Q::integer(1000)))
                .map(Q::ceil)
                .map_err(|why| format!("{why:?}"))
        };
        let counted = cents(certificate.lower())?;
        // A problem that counts a month for less than it earned has no place for it.
        if counted < played.earned {
            return Err(format!(
                "counted {counted} cents of {} earned",
                played.earned
            ));
        }
        Ok(Bounded {
            most: cents(certificate.upper().ok_or("no finite ceiling")?)?,
            counted,
            certificate,
        })
    }
}

/// What the stocks are worth at each cut between two blocks, by the step that starts with them: one answer after each of two rounds. A plan
/// across each cut tells it. On the way forward the plans hand on what the tanks hold, and on the way back what that is worth. A plan that
/// fails ends the search, and `cut_prices` stands in for what is missing: the ceiling gets looser and stays one.
fn worths(horizon: &Horizon, among: Among<'_>) -> Vec<BTreeMap<usize, Vec<i128>>> {
    let steps = horizon.days.len();
    let cuts: Vec<_> = (BLOCK..steps).step_by(BLOCK).collect();
    let mut opening = BTreeMap::from([(0, horizon.opening.clone())]);
    let mut worth = BTreeMap::new();
    let mut rounds = Vec::new();
    for _ in 0..2 {
        for (cut, forward) in cuts
            .iter()
            .map(|cut| (*cut, true))
            .chain(cuts.iter().rev().map(|cut| (*cut, false)))
        {
            let (from, to) = (cut - BLOCK, steps.min(cut + BLOCK));
            let rest = Horizon {
                opening: opening[&from].clone(),
                days: horizon.days[from..].to_vec(),
                ..horizon.clone()
            };
            let closing = worth.get(&to).map_or(rest.marks(to - from), Vec::as_slice);
            let told = rest
                .compile(0..to - from, None, closing, Yields::PLANNER)
                .ok()
                .and_then(|window| {
                    let certificate = among.solve(&window).1?;
                    let held = window.closing(certificate.primal(), BLOCK - 1)?;
                    let held = held.iter().map(|kg| kg.floor()).collect::<Vec<_>>();
                    Some((held, window.values(certificate.dual(), BLOCK - 1)?))
                });
            let Some((held, prices)) = told else {
                rounds.push(worth);
                return rounds;
            };
            if forward {
                opening.insert(cut, held);
            }
            worth.insert(cut, prices);
        }
        rounds.push(worth.clone());
    }
    rounds
}

/// The whole month, with every price and every ship known.
fn month<P: Site<N>, const N: usize>(
    plant: &Plant<'_, P, N>,
    future: &Future<N>,
) -> Result<Horizon, String> {
    let terms = plant.site.terms();
    let days = known(future, terms.ships.hours);
    // Rounded up yields can make a little more than fits.
    let beyond = 1 + (days.len() as i128 * 24 * plant.hour) / GRID;
    let room = std::array::from_fn(|stock| plant.room(stock) + 1 + beyond);
    let opening = std::array::from_fn(|stock| match stock {
        // A ship's load, in whole hours of it.
        FEED => i128::try_from(terms.opening_fg[FEED] / terms.feed_fg).unwrap_or(0) * plant.hour,
        _ => up_to_a_kg(terms.opening_fg[stock]),
    });
    let closing = future.closing().ok_or("a month without a morning")?;
    plant.horizon(&days, opening, room, 0, closing)
}

/// The played month as a point of the problem: what ran, what was sold, what stayed on a ship, and what the tanks then held.
fn point<P: Site<N>, const N: usize>(
    plant: &Plant<'_, P, N>,
    horizon: &Horizon,
    played: &Books<P::Setting, N>,
) -> Result<Vec<Q>, forl_plan::Arithmetic> {
    let runs = plant.settings.len();
    let mut moves = vec![vec![Q::ZERO; horizon.activities.len()]; horizon.days.len()];
    let mut add = |step: usize, place: usize, kg: Q| {
        moves[step][place] = moves[step][place].add(kg)?;
        Ok(())
    };
    for ran in &played.ran {
        let place = plant.settings.iter().position(|one| *one == ran.setting);
        let place = place.expect("its settings are in the list");
        let step = 2 * ran.day + 1;
        let feed = |hours: u32| Q::integer(i128::from(hours) * plant.hour);
        add(step, place, feed(ran.hours))?;
        add(step, runs + N - 1, feed(ran.of - ran.hours))?;
    }
    for &(day, stock, mass_fg) in &played.sold {
        add(
            2 * day,
            runs + stock - 1,
            Q::new(mass_fg as i128, FG_IN_A_KG)?,
        )?;
    }
    let ship = plant.site.terms().ships.hours;
    for &(day, hours) in &played.landed {
        let left = Q::integer(i128::from(ship - hours) * plant.hour);
        add(2 * day + 1, runs + N, left)?;
    }
    let mut held: Vec<_> = horizon.opening.iter().map(|&kg| Q::integer(kg)).collect();
    let mut point = Vec::new();
    for (moves, day) in moves.into_iter().zip(&horizon.days) {
        for &(stock, kg) in &day.arrivals {
            held[stock] = held[stock].add(Q::integer(kg))?;
        }
        for (amount, activity) in moves.iter().zip(&horizon.activities) {
            let draws = activity.feed.map(|feed| (feed, Q::ONE));
            for (stock, share) in draws.into_iter().chain(activity.besides.iter().copied()) {
                held[stock] = held[stock].sub(amount.mul(share)?)?;
            }
            for made in &activity.yields {
                if let Some(stock) = made.stock {
                    held[stock] = held[stock].add(amount.mul(made.nominal)?)?;
                }
            }
        }
        point.extend(moves);
        point.extend_from_slice(&held);
    }
    Ok(point)
}
