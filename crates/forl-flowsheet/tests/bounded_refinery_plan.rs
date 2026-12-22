//! Capped optimization must still replay real whole-cargo refinery accounts.
#[allow(dead_code)]
#[path = "../examples/refinery_plan.rs"]
mod fixture;

use fixture::{campaign, landing_schedule};
use forl_opt::Budget;
use forl_opt::displacement::{self, Arm, BoundedValuation, Error, Freight, Offer, PurchaseVerdict};
use forl_opt::lattice::{BatchOutcome, ProjectionError};
use forl_plan::landing::Schedule;
use forl_plan::production::Campaign;
use forl_plan::{Q, Stop};

fn n(value: i128) -> Q {
    Q::integer(value)
}
fn q(num: i128, den: i128) -> Q {
    Q::new(num, den).unwrap()
}

fn input() -> Campaign {
    let mut input = campaign(n(2), n(10_000));
    // Put deep treatment first: its fractional LP activity branches down to
    // the feasible whole lean run before proving a whole deep run impossible.
    // The operating cards, physical yields, prices and capacities are unchanged.
    input.operations[1].feeds[0].pools[0].reverse();
    input
}

fn offer(schedule: &Schedule) -> Offer {
    Offer {
        column: schedule.purchases()[1],
        quantity: Q::ONE,
        freight: Freight::Delivered,
        risk: Q::ZERO,
    }
}

fn value(schedule: &Schedule, offer: Offer, node_limit: u64) -> BoundedValuation {
    displacement::evaluate_bounded(
        schedule.problem(),
        schedule.steps(),
        offer,
        node_limit,
        &mut Budget::new(100_000),
    )
    .unwrap()
}

#[test]
fn capped_and_complete_dispatches_replay_whole_lots_products_and_original_cash() {
    let schedule = landing_schedule(&input(), true, n(10_000));
    let terms = Offer {
        freight: Freight::Fob(n(500)),
        risk: n(1500),
        ..offer(&schedule)
    };
    let partial = value(&schedule, terms, 2);
    assert!(matches!(partial.base(), BatchOutcome::Optimal(_)));
    assert!(matches!(partial.with(), BatchOutcome::Feasible(_)));
    assert!(partial.with().upper() > partial.with().executed().lower());
    let [base, with] = partial
        .replay_landing(&schedule, &mut Budget::new(100_000))
        .unwrap();

    assert_eq!(base.visits.len(), 2);
    assert_eq!(with.visits.len(), 2);
    assert_eq!(base.visits[0].cargo, Some(0));
    assert_eq!(base.visits[1].cargo, None);
    assert_eq!(with.visits[0].cargo, Some(0));
    assert_eq!(with.visits[1].cargo, Some(1));
    assert_eq!(with.visits[0].peak, vec![n(1), n(0)]);
    assert_eq!(with.visits[0].withdrawn, vec![n(1), n(0)]);
    assert_eq!(with.visits[1].peak, vec![n(0), n(1)]);
    assert_eq!(with.visits[1].withdrawn, vec![n(0), n(1)]);
    assert_eq!(base.visits[1].closing, vec![n(0), n(0)]);
    assert_eq!(with.visits[1].closing, vec![n(0), n(0)]);
    let heavy = &schedule.plant().feeds()[1][0];
    let primal = partial.with().executed().primal();
    assert_eq!(primal[heavy.rate], n(1));
    assert_eq!(primal[heavy.modes[0][0]], n(0)); // Deep requires 2.5 mol H2.
    assert_eq!(primal[heavy.modes[0][1]], n(1)); // Whole lean run uses 1.5 mol.
    let premium = &with.operating.products.sales[1][0];
    let quality = premium.quality.as_ref().unwrap();
    assert!(premium.amount > Q::ZERO);
    assert!(quality[0] <= q(123, 10_000));
    assert_eq!(quality[1], q(7, 10_000));
    assert!(with.operating.products.sales[1][1].amount > Q::ZERO);

    assert_eq!(base.invoices, n(1_000_000));
    assert_eq!(with.invoices, n(2_070_000));
    assert_eq!(base.fees, Q::ZERO);
    assert_eq!(with.fees, n(10_000));
    // Supply compilation moved feed invoices out of the operating accounts.
    assert_eq!(base.operating.feed_cost, Q::ZERO);
    assert_eq!(with.operating.feed_cost, Q::ZERO);
    assert_eq!(base.contribution, partial.base().executed().lower());
    assert_eq!(
        with.contribution.add(n(1_070_000)).unwrap(),
        partial.with().executed().lower()
    );
    assert_eq!(
        with.contribution
            .sub(base.contribution)
            .unwrap()
            .sub(n(2_000))
            .unwrap(),
        partial.witness_gain()
    );

    let complete = value(&schedule, terms, 2048);
    let exact_price = complete.exact_p_star().unwrap();
    let [low, high] = partial.p_star_bounds();
    assert!(low <= exact_price && exact_price <= high);
    let exact = complete
        .replay_landing(&schedule, &mut Budget::new(100_000))
        .unwrap();
    assert_eq!(exact[0], base);
    assert_eq!(exact[1], with);
    assert_eq!(complete.net_gain_bounds(), [complete.witness_gain(); 2]);
}

#[test]
fn new_schedule_inputs_and_process_columns_cannot_reuse_a_cargo_receipt() {
    let input = input();
    let schedule = landing_schedule(&input, true, n(10_000));
    let partial = value(&schedule, offer(&schedule), 2);
    for revised in [
        landing_schedule(&input, true, n(10_001)),
        landing_schedule(&input, false, n(10_000)),
    ] {
        assert_eq!(
            partial.replay_landing(&revised, &mut Budget::new(100_000)),
            Err(Error::Stale)
        );
    }
    let mut changed_quote = input.clone();
    changed_quote.operations[1].feeds[0].cost = changed_quote.operations[1].feeds[0]
        .cost
        .add(Q::ONE)
        .unwrap();
    let revised = landing_schedule(&changed_quote, true, n(10_000));
    assert_eq!(
        partial.replay_landing(&revised, &mut Budget::new(100_000)),
        Err(Error::Stale)
    );

    // The generic optimizer can condition on a processing rate. Physical
    // cargo replay must additionally establish that the column is an invoice.
    let wrong = Offer {
        column: schedule.plant().feeds()[1][0].rate,
        ..offer(&schedule)
    };
    let conditioned_run = value(&schedule, wrong, 2048);
    assert_eq!(
        conditioned_run.replay_landing(&schedule, &mut Budget::new(100_000)),
        Err(Error::InvalidPurchase(wrong.column))
    );
}

#[test]
fn a_blocked_tide_is_distinct_from_a_feasible_but_uneconomic_landing() {
    let input = input();
    let blocked = landing_schedule(&input, false, Q::ZERO);
    assert_eq!(
        displacement::evaluate_bounded(
            blocked.problem(),
            blocked.steps(),
            offer(&blocked),
            2048,
            &mut Budget::new(100_000)
        ),
        Err(Error::Projection(Arm::With, ProjectionError::Infeasible)),
    );

    let costly = landing_schedule(&input, true, n(500_000));
    let priced = value(&costly, offer(&costly), 2048);
    assert_eq!(priced.verdict(), PurchaseVerdict::NotProfitable);
    let [base, with] = priced
        .replay_landing(&costly, &mut Budget::new(100_000))
        .unwrap();
    assert_eq!(with.visits[1].cargo, Some(1));
    assert_eq!(with.fees, n(500_000));
    assert!(with.contribution < base.contribution);
    assert_eq!(
        with.contribution.sub(base.contribution).unwrap(),
        priced.witness_gain()
    );
}

#[test]
fn proof_verification_does_not_pay_for_the_two_physical_replays() {
    let schedule = landing_schedule(&input(), true, n(10_000));
    let terms = offer(&schedule);
    let partial = value(&schedule, terms, 2);
    let mut proof_budget = Budget::new(100_000);
    partial
        .verify(
            schedule.problem(),
            schedule.steps(),
            terms,
            &mut proof_budget,
        )
        .unwrap();
    let proof_work = proof_budget.used();

    for (extra, arm) in [(0, Arm::Base), (1, Arm::With)] {
        assert_eq!(
            partial.replay_landing(&schedule, &mut Budget::new(proof_work + extra)),
            Err(Error::Projection(
                arm,
                ProjectionError::Stopped(Stop::Budget)
            )),
        );
    }
    let mut all_work = Budget::new(proof_work + 2);
    partial.replay_landing(&schedule, &mut all_work).unwrap();
    assert_eq!(all_work.used(), proof_work + 2);
}
