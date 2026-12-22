//! A synthetic BD-122 diagnostic on actual process outputs. No sealed worlds
//! or independently qualified optimization certificate are assumed.
#[allow(dead_code)]
#[path = "../examples/crude_slate.rs"]
mod fixture;

use fixture::{TARGET, grade, prepare, prices, study, train};
use forl_flowsheet::slate::relief::{Group, ReliefError, ReliefStudy};
use forl_flowsheet::slate::{Loads, PlanError, Resource::*};

#[test]
fn the_same_two_charges_drive_the_plant_and_the_contribution_change() {
    let light = grade(false);
    let heavy = grade(true);
    let study = study();
    let report = study
        .compare(light.inputs(), heavy.inputs(), &mut train::Meter(100_000))
        .unwrap();
    assert!(report.supports_swap());
    assert_eq!(light.coker.feed_fg(), 274_040_000_000_000_000);
    assert_eq!(heavy.coker.feed_fg(), 701_100_000_000_000_000);
    for (grade, lean_passes) in [(&light, true), (&heavy, false)] {
        assert_eq!(grade.coker.parcel_digest(), grade.parcel.digest());
        assert_eq!(grade.requote().unwrap().digest(), grade.book.digest());
        for (i, case) in grade.treating.iter().enumerate() {
            assert_eq!(case.plant.receipt.units.len(), 12);
            assert_eq!(case.plant.receipt.energy.residual_j, 0);
            let sample = case.parcel_oil(&grade.parcel, TARGET).unwrap();
            assert_eq!(TARGET.accepts(&sample), lean_passes || i == 1);
            assert!(
                sample.sulfur_fg * 1_000_000_000 <= sample.oil_fg * i128::from(TARGET.sulfur_ppbw)
            );
            let offer = &grade.book.blocks()[0][i];
            assert_eq!(offer.loads[&SulfurNmol], case.nmol("SWS", 1, train::H2S));
            assert_eq!(offer.loads[&AmineNmol], case.nmol("AMINE", 1, train::MEA));
            assert!(case.nmol("AMINE", 0, train::H2S) < case.nmol("WASH", 0, train::H2S));
        }
    }
    for group in [&report.sulfur, &report.bottoms] {
        assert_eq!(group.light.base.choices, [0, 0, 0, 0]);
        assert_eq!(group.light.gain_micro_usd, 0);
        assert_eq!(group.heavy.base.choices, [0, 0, 0, 1]);
        assert_eq!(group.slack_light.gain_micro_usd, 0);
        assert_eq!(group.slack_heavy.gain_micro_usd, 0);
        assert_eq!(group.slack_heavy.base.choices, [1, 0, 1, 0]);
    }
    let sulfur = &report.sulfur.heavy;
    let bottoms = &report.bottoms.heavy;
    assert_eq!(sulfur.base, bottoms.base);
    assert_eq!(
        sulfur.binding,
        std::collections::BTreeSet::from([HydrogenNmol, AmineNmol])
    );
    assert_eq!(
        bottoms.binding,
        std::collections::BTreeSet::from([CokerFeedFg])
    );
    assert_eq!(sulfur.relieved.choices, [1, 0, 1, 1]);
    assert_eq!(bottoms.relieved.choices, [0, 0, 0, 0]);
    let lots = heavy.book.blocks();
    assert_eq!(
        sulfur.gain_micro_usd,
        2 * (lots[0][1].value_micro_usd - lots[0][0].value_micro_usd)
    );
    assert_eq!(
        bottoms.gain_micro_usd,
        lots[1][0].value_micro_usd - lots[1][1].value_micro_usd
    );
    assert_eq!(bottoms.base.used[&FuelOilFg], heavy.coker.feed_fg());
    assert_eq!(bottoms.relieved.used[&FuelOilFg], 0);
    assert_eq!(
        bottoms.relieved.used[&CokerFeedFg],
        2 * heavy.coker.feed_fg()
    );
}

#[test]
fn one_scarce_supply_cannot_unlock_a_mode_that_needs_both() {
    let light = grade(false);
    let heavy = grade(true);
    let all = study();
    let mut meter = train::Meter(1_000_000);
    for row in [HydrogenNmol, AmineNmol, SulfurNmol] {
        let only = ReliefStudy::new(
            all.limits().clone(),
            Loads::from([(row, all.increment(Group::SulfurChain)[&row])]),
            all.increment(Group::BottomsOutlet).clone(),
        )
        .unwrap();
        let r = only
            .compare(light.inputs(), heavy.inputs(), &mut meter)
            .unwrap();
        assert_eq!(r.sulfur.heavy.gain_micro_usd, 0);
        assert!(!r.supports_swap());
        assert!(r.bottoms.supports_swap());
    }
    for &row in all.limits().capacity.keys() {
        all.check_scale(light.inputs(), heavy.inputs(), row, 1000, &mut meter)
            .unwrap();
    }
}

#[test]
fn removing_the_quality_premium_or_making_residue_more_valuable_reverses_dispatch() {
    let study = study();
    for (oil, residue) in [(400_000, 160_000), (800_000, 900_000)] {
        let mut deck = prices();
        deck.treated_oil = oil;
        deck.untreated_residue = residue;
        let light = prepare(false, 1, deck);
        let heavy = prepare(true, 1, deck);
        let r = study
            .compare(light.inputs(), heavy.inputs(), &mut train::Meter(100_000))
            .unwrap();
        assert!(!r.supports_swap());
        if oil == 400_000 {
            assert_eq!(r.sulfur.heavy.gain_micro_usd, 0);
            assert!(r.bottoms.supports_swap());
        } else {
            assert_eq!(r.bottoms.heavy.base.choices, [0, 1, 0, 1]);
            assert_eq!(r.bottoms.heavy.gain_micro_usd, 0);
            assert!(r.sulfur.supports_swap());
        }
    }
}

#[test]
fn replacement_assay_invalidates_every_physical_and_economic_selection() {
    let light = grade(false);
    let original = grade(true);
    let replacement = prepare(true, 2, prices());
    let study = study();
    let mut meter = train::Meter(100_000);
    assert_eq!(original.parcel.whole(), replacement.parcel.whole());
    assert_ne!(original.coker.digest(), replacement.coker.digest());
    assert_ne!(
        original.treating[0].emissions.digest(),
        replacement.treating[0].emissions.digest()
    );
    assert!(
        original.treating[0]
            .parcel_oil(&replacement.parcel, TARGET)
            .is_err()
    );
    assert_ne!(original.book.digest(), replacement.book.digest());
    let a = original.book.solve(study.limits(), &mut meter).unwrap();
    let b = replacement.book.solve(study.limits(), &mut meter).unwrap();
    assert_eq!(a.value_micro_usd, b.value_micro_usd);
    assert_eq!(a.choices, b.choices);
    assert_ne!(a.digest(), b.digest());
    assert!(
        replacement
            .book
            .check(&replacement.parcel, study.limits(), &a)
            .is_err()
    );
    assert_eq!(
        study.compare(
            light.inputs(),
            (&replacement.parcel, &original.book),
            &mut meter
        ),
        Err(ReliefError::Plan(PlanError::StaleParcel)),
    );
}

#[test]
fn the_selected_streams_account_for_each_grain_in_the_crude_after_relief() {
    use fixture::settlement::settle;
    let light = grade(false);
    let heavy = grade(true);
    let study = study();
    let report = study
        .compare(light.inputs(), heavy.inputs(), &mut train::Meter(100_000))
        .unwrap();
    let sulfur = &report.sulfur.heavy;
    let bottoms = &report.bottoms.heavy;
    let initial = settle(&heavy, study.limits(), &sulfur.base).unwrap();
    let upgraded = settle(
        &heavy,
        &study.relieved_limits(Group::SulfurChain).unwrap(),
        &sulfur.relieved,
    )
    .unwrap();
    let coked = settle(
        &heavy,
        &study.relieved_limits(Group::BottomsOutlet).unwrap(),
        &bottoms.relieved,
    )
    .unwrap();
    for actual in [&initial, &upgraded, &coked] {
        assert_eq!(actual.feed_s_nmol, 3_500_000_000);
        assert_eq!(actual.exported_s_nmol(), actual.feed_s_nmol);
    }
    assert_eq!(initial.on_spec_oil_fg, 0);
    assert!(initial.downgraded_oil_fg > 0);
    assert!(upgraded.on_spec_oil_fg > 0);
    assert_eq!(upgraded.downgraded_oil_fg, 0);
    assert_eq!(upgraded.fuel_oil_s_nmol, initial.fuel_oil_s_nmol);
    assert_eq!(coked.fuel_oil_s_nmol, 0);
    assert_eq!(coked.coke_s_nmol, 2 * initial.coke_s_nmol);
    assert_eq!(coked.stack_so2_fg(), initial.stack_so2_fg());
    assert_eq!(coked.marketable_s_nmol, initial.marketable_s_nmol);
    assert!(settle(&heavy, study.limits(), &sulfur.relieved).is_err());
}
