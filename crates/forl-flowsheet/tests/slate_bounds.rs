//! Compare the refinery's route enumerator with an independent fractional
//! LP and an integer projection of its full original-unit constraints.
#[allow(dead_code)]
#[path = "../examples/crude_slate.rs"]
mod fixture;

use fixture::relaxation::{BoundError, certify, formulate, steps};
use fixture::{Grade, grade, study};
use forl_flowsheet::slate::relief::Group;
use forl_flowsheet::slate::{Limits, PlanError, Resource::*, SlatePlan};
use forl_opt::lattice::{Projection, ProjectionError, project};
use forl_opt::{Budget, Outcome, Reference};
use forl_plan::{Q, Solve};

fn compare(g: &Grade, limits: &Limits) -> (SlatePlan, Projection) {
    let mut meter = Budget::new(100_000);
    let discrete = g.book.solve(limits, &mut meter).unwrap();
    let problem = formulate(&g.book, limits).unwrap();
    let Outcome::Optimal(lp) = Reference.solve(&problem, &mut meter).unwrap() else {
        panic!("expected a bounded feasible relaxation");
    };
    assert!(lp.optimal());
    assert!(lp.upper().unwrap() >= Q::integer(discrete.value_micro_usd));
    let proof = certify(&g.parcel, &g.book, limits, &discrete, 512, &mut meter).unwrap();
    proof
        .verify(&problem, &steps(&problem), &mut meter)
        .unwrap();
    assert_eq!(&lp, proof.continuous());
    assert_eq!(
        proof.executed().lower(),
        Q::integer(discrete.value_micro_usd)
    );
    assert_eq!(
        proof.loss(),
        lp.lower().sub(proof.executed().lower()).unwrap()
    );
    assert!(
        proof
            .executed()
            .primal()
            .iter()
            .all(|&v| v == Q::ZERO || v == Q::ONE)
    );
    (discrete, proof)
}

#[test]
fn both_grades_and_each_complete_relief_vector_close_the_integer_gap() {
    let study = study();
    for heavy in [false, true] {
        let g = grade(heavy);
        let (base, initial) = compare(&g, study.limits());
        assert_eq!(initial.loss(), Q::ZERO);
        for group in [Group::BottomsOutlet, Group::SulfurChain] {
            let limits = study.relieved_limits(group).unwrap();
            let (relieved, proof) = compare(&g, &limits);
            assert_eq!(proof.loss(), Q::ZERO);
            let gain = relieved.value_micro_usd - base.value_micro_usd;
            assert_eq!(gain > 0, heavy);
            assert_eq!(
                proof
                    .continuous()
                    .lower()
                    .sub(initial.continuous().lower())
                    .unwrap(),
                Q::integer(gain)
            );
        }
    }
}

#[test]
fn a_fractional_coker_gain_is_unavailable_until_a_whole_residue_fits() {
    let g = grade(true);
    let feed = g.coker.feed_fg();
    let study = study();
    let mut limits = study.limits().clone();
    let margin = g.book.blocks()[1][0].value_micro_usd - g.book.blocks()[1][1].value_micro_usd;
    assert!(margin > 0);
    let (base, _) = compare(&g, &limits);
    for extra in [feed / 2, feed - 1] {
        limits.capacity.insert(CokerFeedFg, feed + extra);
        let (selected, projection) = compare(&g, &limits);
        assert_eq!(selected.value_micro_usd, base.value_micro_usd);
        assert_eq!(selected.used[&FuelOilFg], feed);
        assert_eq!(selected.used[&CokerFeedFg], feed);
        let fraction = Q::new(extra, feed).unwrap();
        assert_eq!(projection.loss(), Q::integer(margin).mul(fraction).unwrap());
        assert!(projection.nodes() > 1);
        let x = projection.continuous().primal();
        assert_eq!(x[2].add(x[6]).unwrap(), Q::ONE.add(fraction).unwrap());
    }
    limits.capacity.insert(CokerFeedFg, 2 * feed);
    let (full, projection) = compare(&g, &limits);
    assert_eq!(projection.loss(), Q::ZERO);
    assert_eq!(full.value_micro_usd, base.value_micro_usd + margin);
    assert_eq!(full.used[&FuelOilFg], 0);
}

#[test]
fn simultaneous_fractional_upgrades_pay_neither_premium_in_the_executable_plan() {
    let g = grade(true);
    let mut limits = study().limits().clone();
    let (base, _) = compare(&g, &limits);
    // Half the additional H₂ and MEA required by a single deep run, and
    // half the additional coker capacity required by the second residue.
    limits.capacity.insert(HydrogenNmol, 3_500_000_000);
    limits.capacity.insert(AmineNmol, 125_000_000);
    limits
        .capacity
        .insert(CokerFeedFg, g.coker.feed_fg() * 3 / 2);
    let (actual, proof) = compare(&g, &limits);
    let blocks = g.book.blocks();
    let deep = blocks[0][1].value_micro_usd - blocks[0][0].value_micro_usd;
    let coke = blocks[1][0].value_micro_usd - blocks[1][1].value_micro_usd;
    assert!(deep > 0 && coke > 0);
    assert_eq!(actual.value_micro_usd, base.value_micro_usd);
    assert_eq!(proof.loss(), Q::new(deep + coke, 2).unwrap());
    let x = proof.continuous().primal();
    assert_eq!(x[1].add(x[5]).unwrap(), Q::new(1, 2).unwrap());
    assert_eq!(x[2].add(x[6]).unwrap(), Q::new(3, 2).unwrap());
    assert_eq!(
        certify(
            &g.parcel,
            &g.book,
            &limits,
            &actual,
            1,
            &mut Budget::new(10_000)
        ),
        Err(BoundError::Projection(ProjectionError::NodeLimit))
    );
}

#[test]
fn feasible_relaxation_can_hide_two_physically_incompatible_outlet_capacities() {
    let g = grade(true);
    let feed = g.coker.feed_fg();
    let mut limits = study().limits().clone();
    limits.capacity.insert(CokerFeedFg, 3 * feed / 2);
    limits.capacity.insert(FuelOilFg, feed / 2);
    let mut meter = Budget::new(100_000);
    let lp = formulate(&g.book, &limits).unwrap();
    assert!(matches!(
        Reference.solve(&lp, &mut meter),
        Ok(Outcome::Optimal(_))
    ));
    assert_eq!(
        g.book.solve(&limits, &mut meter),
        Err(PlanError::NoFeasible)
    );
    assert_eq!(
        project(&lp, &steps(&lp), 512, &mut meter),
        Err(ProjectionError::Infeasible)
    );
}

#[test]
fn every_registered_capacity_and_original_assay_must_follow_the_bound() {
    let current = grade(true);
    let newer = fixture::prepare(true, 2, fixture::prices());
    let mut limits = study().limits().clone();
    let mut meter = Budget::new(100_000);
    let (plan, proof) = compare(&current, &limits);
    let new_lp = formulate(&newer.book, &limits).unwrap();
    assert_ne!(new_lp.digest(), proof.continuous().problem());
    assert_eq!(
        proof.verify(&new_lp, &steps(&new_lp), &mut meter),
        Err(ProjectionError::InvalidProof)
    );
    assert_eq!(
        certify(
            &newer.parcel,
            &current.book,
            &limits,
            &plan,
            512,
            &mut meter
        ),
        Err(BoundError::Plan(PlanError::StaleParcel))
    );
    limits.capacity.remove(&AmineNmol);
    assert_eq!(
        formulate(&current.book, &limits),
        Err(BoundError::Plan(PlanError::MissingCapacity(AmineNmol)))
    );
    limits.capacity.insert(AmineNmol, -1);
    assert_eq!(
        formulate(&current.book, &limits),
        Err(BoundError::Plan(PlanError::InvalidLimits))
    );
}
