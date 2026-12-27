//! RC-53: the best of many settings, found with a few of them in the table and proved for all.

#[path = "rc_32_horizon/plant.rs"]
mod plant;

use forl_opt::SolveError;
use forl_opt::horizon::{Among, Attempt, Failure, ceiling, cut_prices, plan, solve};
use forl_plan::horizon::{Activity, Day, Horizon, Offer, Stock, Window, Yield, Yields};
use forl_plan::{Digest32, Q, Stop};
use plant::{Seeded, exactly, season, steps};

const PIVOTS: u64 = 100_000;
/// The first distillation of the generated plant, and how many more ways there are to run it.
const DISTILL: usize = 3;
const WAYS: usize = 24;

/// A season whose light crude can be distilled in many ways: each moves some of the gasoline into the diesel or back, loses a little of the crude or
/// saves it, and costs more or less. Returns the numbers of all the ways.
fn many_ways(seed: u64, days: usize) -> (Horizon, Vec<usize>) {
    let mut horizon = exactly(season(seed, days, 0));
    let mut dice = Seeded(!seed);
    let mut ways = vec![DISTILL];
    for way in 0..WAYS {
        let mut run = horizon.activities[DISTILL].clone();
        run.name = format!("{}-{way}", run.name);
        let (moved, mut saved) = (dice.from(-60, 60) * 10, dice.from(-10, 10) * 10);
        // Residue, gasoline, diesel, and what is lost. No way saves more than that.
        if run.yields[3].nominal < steps(saved) {
            saved = 0;
        }
        for (made, more) in run
            .yields
            .iter_mut()
            .zip([0, moved + saved, -moved, -saved])
        {
            let share = made.nominal.add(steps(more)).unwrap();
            (made.low, made.nominal, made.high) = (share, share, share);
        }
        ways.push(horizon.activities.len());
        horizon.activities.push(run);
        let costs = dice.from(-40, 40);
        for day in &mut horizon.days {
            let offer = day.offers[DISTILL];
            day.offers.push(Offer {
                profit: offer.profit + costs,
                ..offer
            });
        }
    }
    (horizon, ways)
}

fn window(horizon: &Horizon) -> Window {
    let days = 0..horizon.days.len();
    horizon
        .compile(days, None, &horizon.closing, Yields::PLANNER)
        .unwrap()
}

/// Exact fractions can overflow. Any other failure is a fault.
fn overflows(attempt: &Attempt) -> bool {
    match &attempt.failed {
        None => false,
        Some(Failure::Solver(SolveError::Arithmetic(_) | SolveError::Check(_))) => true,
        Some(other) => panic!("{other:?}"),
    }
}

#[test]
fn a_few_columns_find_what_the_whole_table_finds() {
    let (mut compared, mut first_is_worse, mut columns) = (0, 0, [0, 0]);
    for seed in 0..60 {
        let (horizon, ways) = many_ways(seed, 5);
        let window = window(&horizon);
        let (all, best) = solve(&window, PIVOTS);
        let (few, found) = Among {
            choices: &ways,
            pivots: PIVOTS,
        }
        .solve(&window);
        if overflows(&all) || overflows(&few) {
            continue;
        }
        let (best, found) = (best.unwrap(), found.unwrap());
        assert!(found.optimal(), "seed {seed}");
        assert_eq!(found.upper(), best.upper(), "seed {seed}");
        // The proof is for the problem that has all the ways.
        assert_eq!(found.problem(), window.problem().digest());
        assert_eq!(found.primal().len(), window.problem().variables().len());
        assert!(few.columns < all.columns, "seed {seed}");
        columns = [columns[0] + few.columns, columns[1] + all.columns];
        // The search has something to find: the first way alone earns less.
        let alone = exactly(season(seed, 5, 0));
        let (attempt, certificate) = solve(&self::window(&alone), PIVOTS);
        if !overflows(&attempt) {
            first_is_worse += usize::from(certificate.unwrap().upper() < best.upper());
        }
        // All the tables together have one budget: what they took is enough, and one pivot less is not.
        let within = |pivots| {
            let choices = &ways;
            Among { choices, pivots }.solve(&window).0.failed
        };
        assert_eq!(within(few.pivots), None, "seed {seed}");
        let spent = Failure::Solver(SolveError::Stopped(Stop::Budget));
        assert_eq!(within(few.pivots - 1), Some(spent), "seed {seed}");
        compared += 1;
    }
    println!(
        "compared {compared}, the first way is worse in {first_is_worse}, columns {columns:?}"
    );
    assert!(compared >= 50 && first_is_worse >= 40);
    assert!(3 * columns[0] < 2 * columns[1]);
}

/// The same plan's worth and the same ceiling, whichever way the blocks are solved.
#[test]
fn plans_and_ceilings_agree_with_the_whole_table() {
    let mut compared = 0;
    for seed in 0..12 {
        let (horizon, ways) = many_ways(seed, 6);
        let among = Among {
            choices: &ways,
            pivots: PIVOTS,
        };
        let worth = |planned: forl_opt::horizon::Planned| {
            let first = planned.attempts[0].failed.is_none();
            first.then(|| planned.plan.unwrap().1.lower())
        };
        let all = worth(plan(&horizon, 6, PIVOTS).unwrap());
        let few = worth(among.plan(&horizon, 6).unwrap());
        let cut = cut_prices(&horizon, 3, PIVOTS).unwrap();
        let at = |_| Ok(cut.clone());
        let whole = ceiling(&horizon, 3, PIVOTS, Yields::PLANNER, at).unwrap();
        let blocks = among.ceiling(&horizon, 3, Yields::PLANNER, at).unwrap();
        if all.is_none() || few.is_none() || !whole.split.is_empty() || !blocks.split.is_empty() {
            continue;
        }
        assert_eq!(few, all, "seed {seed}");
        assert_eq!(blocks.bound, whole.bound, "seed {seed}");
        assert!(Q::integer(blocks.bound) >= all.unwrap(), "seed {seed}");
        let near = among.cut_prices(&horizon, 3).unwrap();
        let near = among.ceiling(&horizon, 3, Yields::PLANNER, |_| Ok(near.clone()));
        assert!(
            Q::integer(near.unwrap().bound) >= all.unwrap(),
            "seed {seed}"
        );
        compared += 1;
    }
    println!("compared {compared} of 12");
    assert!(compared >= 9);
}

/// By hand. 90 of crude in a tank for 100, and 50 more land today, so at least 40 have to run. The first way takes two hours of the plant's 60 for each
/// unit, so it can run only 30. The second takes one hour, and earns 3 for each unit less than the first, 5 instead of 8.
fn a_full_tank() -> Horizon {
    let run = |name: &str, load| Activity {
        name: name.into(),
        feed: Some(0),
        besides: vec![],
        lead: 0,
        loads: vec![(0, Q::integer(load))],
        yields: vec![Yield {
            stock: None,
            ..Yield::exact(0, Q::ONE)
        }],
    };
    let offer = |profit| Offer {
        maximum: None,
        profit,
    };
    Horizon {
        context: Digest32::of("forl.opt.rc-53.hand", b"a full tank"),
        units: vec!["distillation".into()],
        stocks: vec![Stock {
            name: "crude".into(),
            minimum: 0,
            maximum: 100,
        }],
        activities: vec![run("slow", 2), run("quick", 1)],
        days: vec![Day {
            limits: vec![60],
            arrivals: vec![(0, 50)],
            offers: vec![offer(8), offer(5)],
            marks: vec![0],
        }],
        opening: vec![90],
        closing: vec![0],
        overnight: false,
    }
}

#[test]
fn a_way_that_makes_it_possible_comes_in_too() {
    let mut horizon = a_full_tank();
    let choices = &[0, 1];
    let among = |pivots| Among { choices, pivots };
    let (attempt, certificate) = among(PIVOTS).solve(&window(&horizon));
    assert!(attempt.failed.is_none(), "{attempt:?}");
    // An hour of the quick way earns 5, and one of the slow way 4: 60 quick ones.
    assert_eq!(certificate.unwrap().upper(), Some(Q::integer(300)));

    // A way that is closed today never comes in, however much it would earn, and then nothing makes it possible.
    horizon.days[0].offers[1].maximum = Some(0);
    let (attempt, certificate) = among(PIVOTS).solve(&window(&horizon));
    assert!(certificate.is_none());
    assert!(matches!(attempt.failed, Some(Failure::Infeasible(_))));
    horizon.days[0].arrivals.clear();
    let (attempt, certificate) = among(PIVOTS).solve(&window(&horizon));
    assert_eq!(attempt.columns, 2, "the slow way and the stock");
    assert_eq!(certificate.unwrap().upper(), Some(Q::integer(240)));
}
