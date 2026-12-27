//! RC-32: a plan for a few days of a small plant, and a ceiling for its season from separate blocks.

#[path = "rc_32_horizon/plant.rs"]
mod plant;

use forl_opt::horizon::{self, Ceiling, Failure, Refusal, ceiling, cut_prices, plan};
use forl_opt::{MAX_CELLS, SolveError, table};
use forl_plan::horizon::{Activity, Day, Horizon, HorizonError, Offer, Stock, Yield, Yields};
use forl_plan::{Digest32, Q, Stop};
use plant::{Seeded, exactly, play, season, steps};

const PIVOTS: u64 = 100_000;
const SEEDS: u64 = 200;

/// Run a check for each seed on four threads, and return the results in the order of the seeds.
fn each_seed<T: Send>(seeds: u64, check: impl Fn(u64) -> T + Sync) -> Vec<T> {
    let check = &check;
    let mut results: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..4)
            .map(|k| {
                scope.spawn(move || {
                    (k..seeds)
                        .step_by(4)
                        .map(|seed| (seed, check(seed)))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    results.sort_by_key(|(seed, _)| *seed);
    results.into_iter().map(|(_, result)| result).collect()
}

/// The optimum of the whole season in one problem, or None if the exact fractions overflow.
fn whole(horizon: &Horizon, yields: Yields) -> Option<Q> {
    let window = horizon
        .compile(0..horizon.days.len(), None, &horizon.closing, yields)
        .unwrap();
    let (attempt, certificate) = horizon::solve(&window, PIVOTS);
    match attempt.failed {
        None => {
            let certificate = certificate.unwrap();
            assert!(certificate.optimal());
            certificate.upper()
        }
        Some(Failure::Solver(SolveError::Arithmetic(_))) => None,
        Some(other) => panic!("{other:?}"),
    }
}

/// One crude, one product, two days. A unit of crude makes 0.8 of product, or from 0.78 to 0.82.
fn two_days() -> Horizon {
    let q = |n| Q::new(n, 100).unwrap();
    let stock = |name: &str| Stock {
        name: name.into(),
        minimum: 0,
        maximum: 100,
    };
    let share = |stock, low, nominal, high| Yield {
        stock,
        low: q(low),
        nominal: q(nominal),
        high: q(high),
    };
    let activity = |name: &str, feed, loads, yields| Activity {
        name: name.into(),
        feed,
        besides: vec![],
        lead: 0,
        loads,
        yields,
    };
    let day = |crude: i128, product: i128| Day {
        limits: vec![60],
        arrivals: vec![],
        offers: [(Some(100), -crude), (None, 0), (Some(100), product)]
            .map(|(maximum, profit)| Offer { maximum, profit })
            .into(),
        marks: vec![crude, product],
    };
    Horizon {
        context: Digest32::of("forl.opt.rc-32.hand", b"two days"),
        units: vec!["distillation".into()],
        stocks: vec![stock("crude"), stock("product")],
        activities: vec![
            activity("buy", None, vec![], vec![Yield::exact(0, Q::ONE)]),
            activity(
                "run",
                Some(0),
                vec![(0, Q::ONE)],
                vec![share(Some(1), 78, 80, 82), share(None, 18, 20, 22)],
            ),
            activity("sell", Some(1), vec![], vec![]),
        ],
        days: vec![day(10, 15), day(12, 20)],
        opening: vec![0, 0],
        closing: vec![0, 0],
        overnight: false,
    }
}

/// By hand: buy 100 at 10 and 20 at 12, run 60 on each day, and sell all the product on the second day at 20.
/// That costs 1,240. With a yield of 0.8 it earns 96 x 20 = 1,920, so 680. At best it earns 98.4 x 20 = 1,968, so 728.
///
/// One day at a time, with crude at 12 and product at 16 between them. The first day buys 100 for 1,000, runs 60 into 49.2
/// of product and keeps it and 40 of crude: 787.2 + 480 - 1,000 = 267.2. The second runs 60 of crude at 12 into 49.2 of
/// product, and buys 50.8 at 16 to fill up the 100 it can sell: 2,000 - 720 - 812.8 = 467.2.
#[test]
fn hand_case() {
    let horizon = two_days();
    let planned = plan(&horizon, 2, PIVOTS).unwrap();
    let (window, certificate) = planned.plan.unwrap();
    assert_eq!(certificate.upper(), Some(Q::integer(680)));
    let amounts = |day| window.moves(certificate.primal(), day).unwrap();
    assert_eq!(amounts(0), [100, 60, 0].map(Q::integer));
    assert_eq!(amounts(1), [20, 60, 96].map(Q::integer));
    let held = window.closing(certificate.primal(), 0).unwrap();
    assert_eq!(held, [40, 48].map(Q::integer));

    assert_eq!(whole(&horizon, Yields::CEILING), Some(Q::integer(728)));
    let blocks = ceiling(&horizon, 1, PIVOTS, Yields::CEILING, |_| Ok(vec![12, 16])).unwrap();
    let bounds: Vec<_> = blocks
        .blocks
        .iter()
        .map(|b| b.certificate.upper().unwrap())
        .collect();
    assert_eq!(
        bounds,
        [Q::new(1_336, 5).unwrap(), Q::new(2_336, 5).unwrap()]
    );
    // 267.2 and 467.2, each rounded up.
    assert_eq!(blocks.bound, 268 + 468);
}

/// The same plant with 100 of crude, and with hydrogen: 0.1 for each unit of crude. It opens with 4 and gets 5 during the first day.
/// Every unit of crude becomes one of product, and the rest is lost. Product earns 20 on the second day and is worth 15 after it.
///
/// By hand: if a day may use what lands in it, the first runs 60, which takes 6 of 9. The second runs 30 and sells all 90: 1,800, and
/// 10 for the crude that is left. If it has to wait, the first day runs 40 and the second 50. Only 40 can be sold on the second day:
/// 800 + 50 x 15 + 10 = 1,560.
#[test]
fn hydrogen_overnight() {
    let mut horizon = two_days();
    horizon.stocks.push(Stock { name: "hydrogen".into(), minimum: 0, maximum: 10 });
    horizon.opening = vec![100, 0, 4];
    horizon.closing = vec![1, 15, 0];
    horizon.activities.remove(0);
    horizon.activities[0].besides = vec![(2, Q::new(1, 10).unwrap())];
    let lost = Yield { stock: None, ..Yield::exact(0, Q::new(1, 10).unwrap()) };
    horizon.activities[0].yields = vec![Yield::exact(1, Q::ONE), lost];
    for day in &mut horizon.days {
        day.offers.remove(0);
        day.offers[1].maximum = None;
        day.marks.push(0);
    }
    horizon.days[0].arrivals = vec![(2, 5)];
    for (overnight, best, moves) in [(false, 1_810, [[60, 0], [30, 90]]), (true, 1_560, [[40, 0], [50, 40]])] {
        horizon.overnight = overnight;
        let (window, certificate) = plan(&horizon, 2, PIVOTS).unwrap().plan.unwrap();
        assert_eq!(certificate.upper(), Some(Q::integer(best)));
        for day in [0, 1] {
            assert_eq!(window.moves(certificate.primal(), day).unwrap(), moves[day].map(Q::integer), "{overnight} {day}");
        }
    }
    // A run may draw nothing from a stock that is not there, nor its own feed twice.
    for besides in [vec![(3, Q::ONE)], vec![(0, Q::ONE)]] {
        let mut wrong = horizon.clone();
        wrong.activities[0].besides = besides;
        assert!(matches!(plan(&wrong, 2, PIVOTS), Err(Refusal::Horizon(HorizonError::Activity(0)))));
    }
}

/// A cargo of 50 cannot land on 90 in a tank for 100 while the unit is down.
#[test]
fn infeasible_says_why() {
    let mut horizon = two_days();
    horizon.opening = vec![90, 0];
    horizon.days[0].limits = vec![0];
    horizon.days[0].arrivals = vec![(0, 50)];
    let planned = plan(&horizon, 2, PIVOTS).unwrap();
    assert!(planned.plan.is_none());
    for attempt in planned.attempts {
        let Some(Failure::Infeasible(rows)) = attempt.failed else { panic!("{:?}", attempt.failed) };
        assert!(rows.contains(&"0.balance.crude".into()) && rows.contains(&"0.limit.distillation".into()), "{rows:?}");
    }
}

/// Every five-day problem of 200 seasons solves in both variants, and the checker closes the gap.
#[test]
fn five_days_solve() {
    let solved = each_seed(SEEDS, |seed| {
        let horizon = season(seed, 5, 0);
        [Yields::PLANNER, Yields::CEILING].map(|yields| whole(&horizon, yields).is_some())
    });
    for variant in [0, 1] {
        let count = solved.iter().filter(|s| s[variant]).count();
        assert_eq!(count, SEEDS as usize, "variant {variant}");
    }
}

/// The solver keeps the prices of its columns from one step to the next. The numbers are from the solver that summed each price from the whole basis.
#[test]
fn kept_prices_lead_through_the_same_steps() {
    let steps = (2..11).map(|days| {
        let horizon = exactly(season(days as u64, days, 0));
        let window = horizon.compile(0..days, None, &horizon.closing, Yields::PLANNER);
        horizon::solve(&window.unwrap(), PIVOTS).0.pivots
    });
    assert_eq!(steps.collect::<Vec<_>>(), [53, 109, 109, 182, 174, 324, 251, 359, 394]);
}

/// Two five-day blocks against one problem of ten days, with good prices, with random ones and with none.
#[test]
fn blocks_never_below_optimum() {
    let compared = each_seed(SEEDS, |seed| {
        let horizon = season(seed, 10, 0);
        let best = whole(&horizon, Yields::PLANNER)?;
        let mut dice = Seeded(seed);
        let random: Vec<_> = horizon
            .marks(5)
            .iter()
            .map(|_| dice.from(0, 10_000))
            .collect();
        let zero = vec![0; horizon.stocks.len()];
        let good = cut_prices(&horizon, 5, PIVOTS).unwrap();
        Some([good, random, zero].map(|prices| {
            let Ceiling { bound, .. } =
                ceiling(&horizon, 5, PIVOTS, Yields::PLANNER, |_| Ok(prices.clone())).unwrap();
            assert!(
                Q::integer(bound) >= best,
                "seed {seed}: {bound} is below {best:?}"
            );
            bound - best.floor()
        }))
    });
    let compared: Vec<_> = compared.into_iter().flatten().collect();
    println!("compared {} of {SEEDS} seasons", compared.len());
    assert!(compared.len() as u64 >= SEEDS * 9 / 10);
    // Good prices are worth their trouble: on average they come closer than random ones or none.
    let total = |k: usize| compared.iter().map(|c| c[k]).sum::<i128>();
    assert!(total(0) < total(1) && total(0) < total(2));
}

/// Planted: the first block gives nothing for its closing stock, while the second still pays for it.
#[test]
fn a_cut_that_forgets_the_closing_stock_falls_below_the_optimum() {
    let below = each_seed(40, |seed| {
        let horizon = season(seed, 10, 0);
        let prices = cut_prices(&horizon, 5, PIVOTS).unwrap();
        let nothing = vec![0; prices.len()];
        let block = |days, opening, closing| {
            let window = horizon
                .compile(days, opening, closing, Yields::PLANNER)
                .unwrap();
            horizon::solve(&window, PIVOTS).1.unwrap().upper().unwrap()
        };
        let first = block(0..5, None, &nothing);
        let second = block(5..10, Some(&prices), &horizon.closing);
        Some(first.add(second).unwrap() < whole(&horizon, Yields::PLANNER)?)
    });
    let below: Vec<_> = below.into_iter().flatten().collect();
    assert!(below.len() >= 36);
    assert!(below.iter().all(|&below| below), "{below:?}");
}

/// Prices that no market has, negative ones too, only make the ceiling loose. A season that was played stays below it.
#[test]
fn absurd_prices_still_bound() {
    each_seed(20, |seed| {
        let horizon = season(seed, 12, 0);
        let (played, _) = play(&horizon, 5, PIVOTS);
        let mut dice = Seeded(seed);
        let absurd = ceiling(&horizon, 4, PIVOTS, Yields::CEILING, |_| {
            Ok(horizon
                .stocks
                .iter()
                .map(|_| dice.from(-1_000_000, 1_000_000))
                .collect())
        });
        let priced = |cut| cut_prices(&horizon, cut, PIVOTS);
        let good = ceiling(&horizon, 4, PIVOTS, Yields::CEILING, priced).unwrap();
        assert!(played <= good.bound, "seed {seed}");
        assert!(good.bound < absurd.unwrap().bound, "seed {seed}");
    });
}

#[test]
fn size_refused_before_solving() {
    let horizon = season(1, 60, 0);
    // Without a single pivot to spend, the solver would report a spent budget.
    let Err(Refusal::TooLong {
        days: 60,
        cells,
        largest,
    }) = plan(&horizon, 60, 0)
    else {
        panic!("60 days were not refused");
    };
    assert!(cells.unwrap() > MAX_CELLS);
    let size = |days| {
        let window = horizon
            .compile(0..days, None, horizon.marks(days), Yields::PLANNER)
            .unwrap();
        table(window.problem()).2.unwrap()
    };
    assert!(size(largest) <= MAX_CELLS && size(largest + 1) > MAX_CELLS);
    let priced = |cut| cut_prices(&horizon, cut, 0);
    let refused = ceiling(&horizon, 60, 0, Yields::CEILING, priced).unwrap_err();
    assert!(matches!(
        refused,
        Refusal::TooLong {
            days: 60,
            largest: 1..,
            ..
        }
    ));
}

/// A spent budget and an overflow each cost the plan a day, until it fits.
#[test]
fn overflow_shortens_the_window() {
    let horizon = season(3, 5, 0);
    let full = plan(&horizon, 5, PIVOTS).unwrap();
    assert_eq!(full.attempts.len(), 1);
    let short = plan(&horizon, 5, full.attempts[0].pivots - 1).unwrap();
    let days: Vec<_> = short.attempts.iter().map(|a| a.days.end).collect();
    assert_eq!(days, (days[days.len() - 1]..=5).rev().collect::<Vec<_>>());
    assert!(days.len() > 1);
    let spent = Failure::Solver(SolveError::Stopped(Stop::Budget));
    assert_eq!(short.attempts[0].failed, Some(spent));
    assert_eq!(short.plan.unwrap().0.days(), 0..days[days.len() - 1]);

    let coarse = overflowing(&horizon);
    let window = coarse.compile(0..5, None, &coarse.closing, FINE).unwrap();
    let (attempt, certificate) = horizon::solve(&window, PIVOTS);
    assert!(matches!(
        attempt.failed,
        Some(Failure::Solver(SolveError::Arithmetic(_)))
    ));
    assert!(certificate.is_none());

    // Not even one day: the caller acts on standing orders.
    let none = plan(&horizon, 5, 0).unwrap();
    assert!(none.plan.is_none() && none.attempts.len() == 5);
}

/// A grid so fine that the fractions of a few days no longer fit.
const FINE: Yields = Yields::Limits(1_000_000_007);

fn overflowing(horizon: &Horizon) -> Horizon {
    let mut horizon = horizon.clone();
    for (k, y) in horizon
        .activities
        .iter_mut()
        .flat_map(|a| &mut a.yields)
        .enumerate()
    {
        if y.low < y.high {
            let shift = Q::new(1 + k as i128, 999_983).unwrap();
            y.nominal = y.nominal.add(shift).unwrap();
            y.high = y.high.add(shift).unwrap();
        }
    }
    horizon
}

#[test]
fn overflow_splits_the_block() {
    let mut seasons = (0..20).map(|seed| overflowing(&season(seed, 6, 0)));
    let horizon = seasons.find(|h| whole(h, FINE).is_none()).unwrap();
    let priced = |cut| Ok(horizon.marks(cut).to_vec());
    let bounded = ceiling(&horizon, 6, PIVOTS, FINE, priced).unwrap();
    assert!(!bounded.split.is_empty());
    let overflow =
        |a: &horizon::Attempt| matches!(a.failed, Some(Failure::Solver(SolveError::Arithmetic(_))));
    assert!(bounded.split.iter().all(overflow));
    // The blocks still cover every day once, in order.
    let mut next = 0;
    for block in &bounded.blocks {
        assert_eq!(block.attempt.days.start, next);
        next = block.attempt.days.end;
    }
    assert_eq!(next, 6);

    let refused = ceiling(&horizon, 6, 0, FINE, priced).unwrap_err();
    assert!(matches!(refused, Refusal::NoBound { day: 0, .. }));
}

/// Yields to 1/10,000, once as they are and once as limits on a grid of 1/1000.
#[test]
fn outward_never_below_exact_yields() {
    each_seed(60, |seed| {
        let horizon = exactly(season(seed, 4, 0));
        let exact = whole(&horizon, Yields::Nominal(plant::STEP)).unwrap();
        let outward = whole(&horizon, Yields::CEILING).unwrap();
        assert!(outward >= exact, "seed {seed}");
    });
}

/// The played season is feasible with the true yields, to the kilogram.
#[test]
fn a_ceiling_covers_a_played_season() {
    each_seed(8, |seed| {
        let horizon = season(seed, 30, 0);
        let (played, idle) = play(&horizon, 5, PIVOTS);
        let priced = |cut| cut_prices(&horizon, cut, PIVOTS);
        let bounded = ceiling(&horizon, 5, PIVOTS, Yields::CEILING, priced).unwrap();
        assert!(played <= bounded.bound, "seed {seed}");
        assert_eq!(idle, 0, "seed {seed}");
        assert_eq!(
            bounded.cuts.keys().copied().collect::<Vec<_>>(),
            [5, 10, 15, 20, 25]
        );
    });
}

/// A purchase takes three days to arrive, so orders cross the cut. The block that receives one pays for it.
#[test]
fn an_order_may_cross_a_cut() {
    each_seed(40, |seed| {
        let horizon = season(seed, 10, 3);
        let Some(best) = whole(&horizon, Yields::PLANNER) else {
            return;
        };
        let priced = |cut| cut_prices(&horizon, cut, PIVOTS);
        for days in [5, 2] {
            let blocks = ceiling(&horizon, days, PIVOTS, Yields::PLANNER, priced).unwrap();
            assert!(Q::integer(blocks.bound) >= best, "seed {seed}, {days} days");
        }
    });
    let mut horizon = season(0, 10, 3);
    let window = horizon.compile(
        5..10,
        Some(horizon.marks(5)),
        &horizon.closing,
        Yields::PLANNER,
    );
    let names: Vec<_> = window
        .unwrap()
        .problem()
        .variables()
        .iter()
        .map(|v| v.name.clone())
        .collect();
    assert!(
        names.contains(&"2.buy-light-crude".into()) && !names.contains(&"8.buy-light-crude".into())
    );
    horizon.days[8].offers[0].profit = 1;
    let refused = horizon
        .compile(0..5, None, horizon.marks(5), Yields::PLANNER)
        .unwrap_err();
    assert_eq!(
        refused,
        HorizonError::LateOrder {
            day: 8,
            activity: 0
        }
    );
}

#[test]
fn same_inputs_same_problem() {
    for yields in [Yields::PLANNER, Yields::CEILING] {
        let build = |seed| {
            let horizon = season(seed, 5, 0);
            let window = horizon
                .compile(0..5, None, &horizon.closing, yields)
                .unwrap();
            window.problem().clone()
        };
        let (a, b) = (build(7), build(7));
        assert_eq!(a.digest(), b.digest());
        assert_eq!(a.rows(), b.rows());
        assert_ne!(a.digest(), build(8).digest());
    }
}

#[test]
fn malformed_plants_are_refused() {
    let build = |change: &dyn Fn(&mut Horizon)| {
        let mut horizon = two_days();
        change(&mut horizon);
        horizon
            .compile(0..2, None, &[0, 0], Yields::PLANNER)
            .map(|_| ())
            .unwrap_err()
    };
    use HorizonError::{Activity, Day, Stock, Window};
    assert_eq!(build(&|h| h.opening.truncate(1)), Window);
    assert_eq!(build(&|h| h.stocks[1].minimum = 101), Stock(1));
    // More comes out than goes in, or less.
    assert_eq!(
        build(&|h| h.activities[1].yields[0].low = steps(8_300)),
        Activity(1)
    );
    assert_eq!(
        build(&|h| {
            h.activities[1].yields.truncate(1);
        }),
        Activity(1)
    );
    // A run cannot deliver later, and a purchase cannot be uncertain.
    assert_eq!(build(&|h| h.activities[1].lead = 1), Activity(1));
    assert_eq!(
        build(&|h| h.activities[0].yields[0].low = Q::ZERO),
        Activity(0)
    );
    assert_eq!(build(&|h| h.activities[1].loads[0].0 = 1), Activity(1));
    assert_eq!(build(&|h| h.days[1].limits[0] = -1), Day(1));
    assert_eq!(build(&|h| h.days[0].arrivals.push((2, 5))), Day(0));
    let horizon = two_days();
    let window = |days, opening| {
        horizon
            .compile(days, opening, &[0, 0], Yields::PLANNER)
            .map(|_| ())
    };
    // The second day cannot start from known stock.
    assert_eq!(window(1..2, None), Err(Window));
    assert_eq!(window(0..3, None), Err(Window));
    assert_eq!(window(0..2, Some(&[1][..])), Err(Window));
}
